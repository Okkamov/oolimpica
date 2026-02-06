//! PostgreSQL repository implementations for social data.
//!
//! Implements [`CommunityRepository`] and [`GroupRepository`] traits from
//! `ool-db` backed by a connection pool to PostgreSQL.  All queries target
//! the `social` schema.

use chrono::{DateTime, Utc};
use ool_db::{CommunityRepository, DbError, GroupRepository};
use ool_domain::{Community, CommunityId, Group, GroupChildType, GroupId, NewCommunity, NewGroup, UserId};
use sqlx::{PgPool, Row};
use uuid::Uuid;

// ── Helpers ─────────────────────────────────────────────────────────────

/// Convert a [`GroupChildType`] to the lowercase TEXT representation stored
/// in the database (`"individual"`, `"community"`, `"group"`).
fn child_type_to_str(ct: GroupChildType) -> &'static str {
    match ct {
        GroupChildType::Individual => "individual",
        GroupChildType::Community => "community",
        GroupChildType::Group => "group",
    }
}

// ── PgCommunityRepository ───────────────────────────────────────────────

/// PostgreSQL-backed implementation of [`CommunityRepository`].
///
/// All reads and writes target the `social.communities` and
/// `social.community_members` tables.
pub struct PgCommunityRepository {
    /// The connection pool used for all database operations.
    pool: PgPool,
}

impl PgCommunityRepository {
    /// Create a new `PgCommunityRepository` from the given connection pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Map a [`sqlx::postgres::PgRow`] from `social.communities` into a [`Community`].
fn map_community_row(row: sqlx::postgres::PgRow) -> Community {
    Community {
        id: CommunityId(row.get::<Uuid, _>("id")),
        name: row.get("name"),
        description: row.get("description"),
        owner_id: UserId(row.get::<Uuid, _>("owner_id")),
        avatar_url: row.get("avatar_url"),
        member_count: row.get::<i32, _>("member_count") as u32,
        created_at: row.get::<DateTime<Utc>, _>("created_at"),
        updated_at: row.get::<DateTime<Utc>, _>("updated_at"),
    }
}

impl CommunityRepository for PgCommunityRepository {
    /// Insert a new community into `social.communities`.
    ///
    /// A fresh [`CommunityId`] is generated via `CommunityId::new()` and
    /// `member_count` starts at `0`.
    async fn create_community(
        &self,
        owner_id: UserId,
        new: &NewCommunity,
    ) -> Result<Community, DbError> {
        let id = CommunityId::new();

        let row = sqlx::query(
            "INSERT INTO social.communities (id, name, description, owner_id, member_count) \
             VALUES ($1, $2, $3, $4, 0) \
             RETURNING id, name, description, owner_id, avatar_url, member_count, created_at, updated_at",
        )
        .bind(id.0)
        .bind(&new.name)
        .bind(&new.description)
        .bind(owner_id.0)
        .fetch_one(&self.pool)
        .await?;

        Ok(map_community_row(row))
    }

    /// Look up a community by its primary key.
    ///
    /// Returns `Ok(None)` when the id does not match any row.
    async fn find_by_id(&self, id: CommunityId) -> Result<Option<Community>, DbError> {
        let row = sqlx::query(
            "SELECT id, name, description, owner_id, avatar_url, member_count, created_at, updated_at \
             FROM social.communities WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_community_row))
    }

    /// Add a user to a community.
    ///
    /// Inserts into `social.community_members` and increments
    /// `social.communities.member_count` atomically inside a transaction.
    async fn add_member(
        &self,
        community_id: CommunityId,
        user_id: UserId,
    ) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            "INSERT INTO social.community_members (community_id, user_id) \
             VALUES ($1, $2)",
        )
        .bind(community_id.0)
        .bind(user_id.0)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "UPDATE social.communities \
             SET member_count = member_count + 1, updated_at = NOW() \
             WHERE id = $1",
        )
        .bind(community_id.0)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Remove a user from a community.
    ///
    /// Deletes from `social.community_members` and decrements
    /// `social.communities.member_count` atomically inside a transaction.
    async fn remove_member(
        &self,
        community_id: CommunityId,
        user_id: UserId,
    ) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            "DELETE FROM social.community_members \
             WHERE community_id = $1 AND user_id = $2",
        )
        .bind(community_id.0)
        .bind(user_id.0)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "UPDATE social.communities \
             SET member_count = member_count - 1, updated_at = NOW() \
             WHERE id = $1",
        )
        .bind(community_id.0)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }
}

// ── PgGroupRepository ───────────────────────────────────────────────────

/// PostgreSQL-backed implementation of [`GroupRepository`].
///
/// All reads and writes target the `social.groups`, `social.group_edges`,
/// and `social.group_closure` tables.
pub struct PgGroupRepository {
    /// The connection pool used for all database operations.
    pool: PgPool,
}

impl PgGroupRepository {
    /// Create a new `PgGroupRepository` from the given connection pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Map a [`sqlx::postgres::PgRow`] from `social.groups` into a [`Group`].
fn map_group_row(row: sqlx::postgres::PgRow) -> Group {
    Group {
        id: GroupId(row.get::<Uuid, _>("id")),
        name: row.get("name"),
        description: row.get("description"),
        owner_id: UserId(row.get::<Uuid, _>("owner_id")),
        avatar_url: row.get("avatar_url"),
        created_at: row.get::<DateTime<Utc>, _>("created_at"),
        updated_at: row.get::<DateTime<Utc>, _>("updated_at"),
    }
}

impl GroupRepository for PgGroupRepository {
    /// Insert a new group into `social.groups` and add a self-referencing
    /// row in `social.group_closure` (depth 0).
    async fn create_group(
        &self,
        owner_id: UserId,
        new: &NewGroup,
    ) -> Result<Group, DbError> {
        let id = GroupId::new();

        let mut tx = self.pool.begin().await?;

        let row = sqlx::query(
            "INSERT INTO social.groups (id, name, description, owner_id) \
             VALUES ($1, $2, $3, $4) \
             RETURNING id, name, description, owner_id, avatar_url, created_at, updated_at",
        )
        .bind(id.0)
        .bind(&new.name)
        .bind(&new.description)
        .bind(owner_id.0)
        .fetch_one(&mut *tx)
        .await?;

        // Self-referencing closure row (every node is its own ancestor at depth 0).
        sqlx::query(
            "INSERT INTO social.group_closure (ancestor_id, descendant_id, depth) \
             VALUES ($1, $1, 0)",
        )
        .bind(id.0)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(map_group_row(row))
    }

    /// Look up a group by its primary key.
    ///
    /// Returns `Ok(None)` when the id does not match any row.
    async fn find_by_id(&self, id: GroupId) -> Result<Option<Group>, DbError> {
        let row = sqlx::query(
            "SELECT id, name, description, owner_id, avatar_url, created_at, updated_at \
             FROM social.groups WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_group_row))
    }

    /// Add a child entity to a parent group.
    ///
    /// Within a single transaction this method:
    /// 1. Inserts a direct edge into `social.group_edges`.
    /// 2. Inserts a self-closure row for the child (depth 0) if it does not
    ///    already exist.
    /// 3. Updates the closure table by combining every ancestor of the parent
    ///    (including the parent itself) with every descendant of the child
    ///    (including the child itself).
    async fn add_child(
        &self,
        parent_id: GroupId,
        child_id: Uuid,
        child_type: GroupChildType,
    ) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;

        // 1. Direct edge.
        sqlx::query(
            "INSERT INTO social.group_edges (parent_id, child_id, child_type) \
             VALUES ($1, $2, $3)",
        )
        .bind(parent_id.0)
        .bind(child_id)
        .bind(child_type_to_str(child_type))
        .execute(&mut *tx)
        .await?;

        // 2. Ensure the child has a self-closure row.
        sqlx::query(
            "INSERT INTO social.group_closure (ancestor_id, descendant_id, depth) \
             VALUES ($1, $1, 0) \
             ON CONFLICT (ancestor_id, descendant_id) DO NOTHING",
        )
        .bind(child_id)
        .execute(&mut *tx)
        .await?;

        // 3. Closure maintenance: cross-join ancestors of parent with
        //    descendants of child, adding the appropriate depth.
        sqlx::query(
            "INSERT INTO social.group_closure (ancestor_id, descendant_id, depth) \
             SELECT p.ancestor_id, c.descendant_id, p.depth + c.depth + 1 \
             FROM social.group_closure p \
             CROSS JOIN social.group_closure c \
             WHERE p.descendant_id = $1 \
               AND c.ancestor_id = $2 \
             ON CONFLICT (ancestor_id, descendant_id) DO NOTHING",
        )
        .bind(parent_id.0)
        .bind(child_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Remove a child entity from a parent group.
    ///
    /// Within a single transaction this method:
    /// 1. Deletes the direct edge from `social.group_edges`.
    /// 2. Removes all closure paths that pass through this edge — i.e. every
    ///    `(ancestor, descendant)` pair where the ancestor is an ancestor of
    ///    the parent (or the parent itself) and the descendant is a descendant
    ///    of the child (or the child itself).
    async fn remove_child(
        &self,
        parent_id: GroupId,
        child_id: Uuid,
    ) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;

        // 1. Remove the direct edge.
        sqlx::query(
            "DELETE FROM social.group_edges \
             WHERE parent_id = $1 AND child_id = $2",
        )
        .bind(parent_id.0)
        .bind(child_id)
        .execute(&mut *tx)
        .await?;

        // 2. Remove closure entries that pass through this edge.
        //    These are all (ancestor, descendant) pairs where `ancestor` is
        //    an ancestor-or-self of parent_id and `descendant` is a
        //    descendant-or-self of child_id.
        sqlx::query(
            "DELETE FROM social.group_closure \
             WHERE ancestor_id IN ( \
                 SELECT ancestor_id FROM social.group_closure WHERE descendant_id = $1 \
             ) \
             AND descendant_id IN ( \
                 SELECT descendant_id FROM social.group_closure WHERE ancestor_id = $2 \
             ) \
             AND depth > 0",
        )
        .bind(parent_id.0)
        .bind(child_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Return all ancestor group IDs for the given entity.
    ///
    /// Self-referencing rows (depth 0) are excluded.
    async fn get_ancestors(&self, id: Uuid) -> Result<Vec<GroupId>, DbError> {
        let rows = sqlx::query(
            "SELECT ancestor_id FROM social.group_closure \
             WHERE descendant_id = $1 AND depth > 0",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .iter()
            .map(|r| GroupId(r.get::<Uuid, _>("ancestor_id")))
            .collect())
    }

    /// Return all descendant entity IDs for the given group.
    ///
    /// Self-referencing rows (depth 0) are excluded.
    async fn get_descendants(&self, id: GroupId) -> Result<Vec<Uuid>, DbError> {
        let rows = sqlx::query(
            "SELECT descendant_id FROM social.group_closure \
             WHERE ancestor_id = $1 AND depth > 0",
        )
        .bind(id.0)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .iter()
            .map(|r| r.get::<Uuid, _>("descendant_id"))
            .collect())
    }

    /// Check whether adding `child_id` under `parent_id` would create a cycle.
    ///
    /// A cycle exists if `child_id` is already an ancestor of `parent_id`
    /// in the closure table.
    async fn check_cycle(
        &self,
        parent_id: GroupId,
        child_id: Uuid,
    ) -> Result<bool, DbError> {
        let row = sqlx::query(
            "SELECT EXISTS( \
                 SELECT 1 FROM social.group_closure \
                 WHERE ancestor_id = $1 AND descendant_id = $2 \
             ) AS has_cycle",
        )
        .bind(child_id)
        .bind(parent_id.0)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.get::<bool, _>("has_cycle"))
    }
}
