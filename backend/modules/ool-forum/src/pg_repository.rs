//! PostgreSQL-backed implementation of [`ForumRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `forum` schema.
//! The implementation targets three tables:
//!
//! - `forum.forum_configs` — per-entity forum configuration (ensures a forum
//!   exists for each community / group before threads can be created).
//! - `forum.threads` — discussion threads linked to a forum config.
//! - `forum.posts` — individual posts (replies) within a thread.

use chrono::{DateTime, Utc};
use ool_db::DbError;
use ool_domain::UserId;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::repository::ForumRepository;
use crate::types::{ForumThread, NewPost, NewThread, Post, PostId, ThreadId};

// ── Helpers ─────────────────────────────────────────────────────────────

/// Map a [`sqlx::postgres::PgRow`] into a [`ForumThread`].
///
/// Expects the row to contain columns from a `threads JOIN forum_configs`
/// query so that `entity_id` is available.
fn map_thread_row(row: &sqlx::postgres::PgRow) -> ForumThread {
    ForumThread {
        id: ThreadId(row.get::<Uuid, _>("id")),
        forum_entity_id: row.get::<Uuid, _>("entity_id"),
        author_id: UserId(row.get::<Uuid, _>("author_id")),
        title: row.get("title"),
        is_pinned: row.get("pinned"),
        is_locked: row.get("locked"),
        post_count: row.get::<i32, _>("post_count") as u32,
        created_at: row.get::<DateTime<Utc>, _>("created_at"),
        updated_at: row.get::<DateTime<Utc>, _>("updated_at"),
    }
}

/// Map a [`sqlx::postgres::PgRow`] from `forum.posts` into a [`Post`].
fn map_post_row(row: &sqlx::postgres::PgRow) -> Post {
    Post {
        id: PostId(row.get::<Uuid, _>("id")),
        thread_id: ThreadId(row.get::<Uuid, _>("thread_id")),
        author_id: UserId(row.get::<Uuid, _>("author_id")),
        body: row.get("content"),
        parent_post_id: row
            .get::<Option<Uuid>, _>("parent_id")
            .map(PostId),
        is_edited: false,
        created_at: row.get::<DateTime<Utc>, _>("created_at"),
        updated_at: row.get::<DateTime<Utc>, _>("updated_at"),
    }
}

// ── PgForumRepository ───────────────────────────────────────────────────

/// PostgreSQL-backed implementation of [`ForumRepository`].
///
/// All reads and writes target the `forum.forum_configs`, `forum.threads`,
/// and `forum.posts` tables using `sqlx::PgPool`.
pub struct PgForumRepository {
    /// The connection pool used for all database operations.
    pool: PgPool,
}

impl PgForumRepository {
    /// Create a new `PgForumRepository` from the given connection pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ForumRepository for PgForumRepository {
    /// Create a new thread and its initial post, returning the thread.
    ///
    /// Inside a single transaction this method:
    /// 1. Ensures a `forum_configs` row exists for the target entity
    ///    (`INSERT … ON CONFLICT DO NOTHING`).
    /// 2. Retrieves the `forum_config_id`.
    /// 3. Inserts the thread into `forum.threads` with `post_count = 1`.
    /// 4. Inserts the first post into `forum.posts`.
    async fn create_thread(
        &self,
        author_id: UserId,
        new: &NewThread,
    ) -> Result<ForumThread, DbError> {
        let thread_id = ThreadId::new();
        let post_id = PostId::new();
        let now = Utc::now();

        let mut tx = self.pool.begin().await?;

        // 1. Ensure forum config exists for this entity.
        sqlx::query(
            "INSERT INTO forum.forum_configs (id, entity_type, entity_id, enabled, created_at) \
             VALUES ($1, 'community', $2, TRUE, $3) \
             ON CONFLICT (entity_type, entity_id) DO NOTHING",
        )
        .bind(Uuid::now_v7())
        .bind(new.forum_entity_id)
        .bind(now)
        .execute(&mut *tx)
        .await?;

        // 2. Retrieve the forum_config_id.
        let config_row = sqlx::query(
            "SELECT id FROM forum.forum_configs WHERE entity_id = $1 LIMIT 1",
        )
        .bind(new.forum_entity_id)
        .fetch_one(&mut *tx)
        .await?;

        let forum_config_id: Uuid = config_row.get("id");

        // 3. Insert the thread.
        sqlx::query(
            "INSERT INTO forum.threads \
                 (id, forum_config_id, author_id, title, pinned, locked, post_count, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, FALSE, FALSE, 1, $5, $5)",
        )
        .bind(thread_id.0)
        .bind(forum_config_id)
        .bind(author_id.0)
        .bind(&new.title)
        .bind(now)
        .execute(&mut *tx)
        .await?;

        // 4. Insert the initial post.
        sqlx::query(
            "INSERT INTO forum.posts (id, thread_id, author_id, content, parent_id, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, NULL, $5, $5)",
        )
        .bind(post_id.0)
        .bind(thread_id.0)
        .bind(author_id.0)
        .bind(&new.body)
        .bind(now)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(ForumThread {
            id: thread_id,
            forum_entity_id: new.forum_entity_id,
            author_id,
            title: new.title.clone(),
            is_pinned: false,
            is_locked: false,
            post_count: 1,
            created_at: now,
            updated_at: now,
        })
    }

    /// Look up a thread by its ID.
    ///
    /// Joins `forum.threads` with `forum.forum_configs` to resolve the
    /// `forum_entity_id`. Returns `Ok(None)` when no matching row exists.
    async fn find_thread_by_id(
        &self,
        id: ThreadId,
    ) -> Result<Option<ForumThread>, DbError> {
        let maybe_row = sqlx::query(
            "SELECT t.id, fc.entity_id, t.author_id, t.title, \
                    t.pinned, t.locked, t.post_count, t.created_at, t.updated_at \
             FROM forum.threads t \
             JOIN forum.forum_configs fc ON t.forum_config_id = fc.id \
             WHERE t.id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?;

        Ok(maybe_row.as_ref().map(map_thread_row))
    }

    /// List threads for a given forum entity (community or group), with pagination.
    ///
    /// Threads are ordered by pinned status (pinned first), then by creation
    /// date descending.
    async fn list_threads(
        &self,
        forum_entity_id: Uuid,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ForumThread>, DbError> {
        let rows = sqlx::query(
            "SELECT t.id, fc.entity_id, t.author_id, t.title, \
                    t.pinned, t.locked, t.post_count, t.created_at, t.updated_at \
             FROM forum.threads t \
             JOIN forum.forum_configs fc ON t.forum_config_id = fc.id \
             WHERE fc.entity_id = $1 \
             ORDER BY t.pinned DESC, t.created_at DESC \
             LIMIT $2 OFFSET $3",
        )
        .bind(forum_entity_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.iter().map(map_thread_row).collect())
    }

    /// Create a new post (reply) in a thread.
    ///
    /// Inserts into `forum.posts` and increments `post_count` on the parent
    /// thread atomically inside a transaction.
    async fn create_post(
        &self,
        thread_id: ThreadId,
        author_id: UserId,
        new: &NewPost,
    ) -> Result<Post, DbError> {
        let post_id = PostId::new();
        let now = Utc::now();

        let mut tx = self.pool.begin().await?;

        // Insert the post.
        sqlx::query(
            "INSERT INTO forum.posts (id, thread_id, author_id, content, parent_id, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $6)",
        )
        .bind(post_id.0)
        .bind(thread_id.0)
        .bind(author_id.0)
        .bind(&new.body)
        .bind(new.parent_post_id.map(|p| p.0))
        .bind(now)
        .execute(&mut *tx)
        .await?;

        // Bump the thread's post count.
        sqlx::query(
            "UPDATE forum.threads SET post_count = post_count + 1, updated_at = $2 WHERE id = $1",
        )
        .bind(thread_id.0)
        .bind(now)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(Post {
            id: post_id,
            thread_id,
            author_id,
            body: new.body.clone(),
            parent_post_id: new.parent_post_id,
            is_edited: false,
            created_at: now,
            updated_at: now,
        })
    }

    /// List posts in a thread, ordered by creation date ascending, with pagination.
    async fn list_posts(
        &self,
        thread_id: ThreadId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Post>, DbError> {
        let rows = sqlx::query(
            "SELECT id, thread_id, author_id, content, parent_id, created_at, updated_at \
             FROM forum.posts \
             WHERE thread_id = $1 \
             ORDER BY created_at ASC \
             LIMIT $2 OFFSET $3",
        )
        .bind(thread_id.0)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.iter().map(map_post_row).collect())
    }

    /// Lock a thread, preventing new replies.
    ///
    /// Sets `locked = TRUE` and bumps `updated_at`.
    async fn lock_thread(&self, id: ThreadId) -> Result<(), DbError> {
        let result = sqlx::query(
            "UPDATE forum.threads SET locked = TRUE, updated_at = NOW() WHERE id = $1",
        )
        .bind(id.0)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!("thread {id} not found")));
        }

        Ok(())
    }

    /// Pin a thread to the top of listings.
    ///
    /// Sets `pinned = TRUE` and bumps `updated_at`.
    async fn pin_thread(&self, id: ThreadId) -> Result<(), DbError> {
        let result = sqlx::query(
            "UPDATE forum.threads SET pinned = TRUE, updated_at = NOW() WHERE id = $1",
        )
        .bind(id.0)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!("thread {id} not found")));
        }

        Ok(())
    }
}
