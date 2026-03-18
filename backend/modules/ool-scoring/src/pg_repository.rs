//! PostgreSQL-backed implementation of [`ScoreRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `scoring` schema.

use ool_db::pool::DbPool;
use ool_db::{DbError, ScoreRepository};
use ool_domain::activity::{ActivityInstanceId, RankOrder};
use ool_domain::scoring::{LeaderboardEntry, Score};
use ool_domain::user::UserId;
use sqlx::Row;
use uuid::Uuid;

/// PostgreSQL implementation of the [`ScoreRepository`] trait.
///
/// Operates against the `scoring.scores` and `scoring.leaderboards`
/// tables using `sqlx::PgPool`.
pub struct PgScoreRepository {
    pool: DbPool,
}

impl PgScoreRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl ScoreRepository for PgScoreRepository {
    /// Insert or update a score for a (activity_instance, user) pair.
    ///
    /// Uses `INSERT … ON CONFLICT` to atomically upsert the score row,
    /// updating `value`, `breakdown`, and `computed_at` when a row for
    /// the same instance + user already exists.
    async fn upsert_score(&self, score: &Score) -> Result<(), DbError> {
        sqlx::query(
            r#"
            INSERT INTO scoring.scores (id, activity_instance_id, user_id, value, breakdown, computed_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (activity_instance_id, user_id)
            DO UPDATE SET
                value = EXCLUDED.value,
                breakdown = EXCLUDED.breakdown,
                computed_at = EXCLUDED.computed_at
            "#,
        )
        .bind(score.id)
        .bind(score.activity_instance_id.0)
        .bind(score.user_id.0)
        .bind(score.value)
        .bind(&score.breakdown)
        .bind(score.computed_at)
        .execute(self.pool.inner())
        .await?;

        Ok(())
    }

    /// Retrieve the leaderboard for a given activity instance.
    ///
    /// Reads from the `scoring.leaderboards` table, ordered by `rank ASC`,
    /// limited to the requested number of entries.
    async fn get_leaderboard(
        &self,
        instance_id: ActivityInstanceId,
        rank_order: RankOrder,
        limit: u32,
    ) -> Result<Vec<LeaderboardEntry>, DbError> {
        let order_sql = match rank_order {
            RankOrder::Asc => "ASC",
            RankOrder::Desc => "DESC",
        };
        let sql = format!(
            r#"
            SELECT
                ROW_NUMBER() OVER (ORDER BY s.value {order_sql}, s.computed_at ASC) AS rank,
                s.user_id,
                COALESCE(u.display_name, s.user_id::text) AS display_name,
                s.value AS score,
                s.computed_at AS updated_at
            FROM scoring.scores s
            LEFT JOIN auth.users u ON u.id = s.user_id
            WHERE s.activity_instance_id = $1
            ORDER BY s.value {order_sql}, s.computed_at ASC
            LIMIT $2
            "#
        );

        let rows = sqlx::query(&sql)
            .bind(instance_id.0)
            .bind(limit as i64)
            .fetch_all(self.pool.inner())
            .await?;

        rows.iter()
            .map(|row| {
                Ok(LeaderboardEntry {
                    rank: row.try_get::<i32, _>("rank")? as u32,
                    user_id: UserId(row.try_get::<Uuid, _>("user_id")?),
                    display_name: row.try_get("display_name")?,
                    score: row.try_get("score")?,
                    updated_at: row.try_get("updated_at")?,
                })
            })
            .collect()
    }
}
