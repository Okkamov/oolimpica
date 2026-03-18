//! PostgreSQL-backed implementation of [`TrackingRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `tracking` schema.
//! Tracking points are stored in a TimescaleDB hypertable with PostGIS
//! `geometry(PointZ, 4326)` locations.

use std::fmt::Write;

use ool_db::{DbError, DbPool, TrackingRepository};
use ool_domain::{ActivityInstanceId, TrackingPoint, TrackingSession, TrackingSessionId, UserId};
use sqlx::Row;

/// PostgreSQL implementation of the [`TrackingRepository`] trait.
///
/// Wraps a [`DbPool`] and executes queries against the `tracking` schema.
#[derive(Debug, Clone)]
pub struct PgTrackingRepository {
    pool: DbPool,
}

impl PgTrackingRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl TrackingRepository for PgTrackingRepository {
    /// Insert a new tracking session into `tracking.tracking_sessions`.
    ///
    /// Returns the session as persisted (with server-side defaults applied).
    async fn create_session(&self, session: &TrackingSession) -> Result<TrackingSession, DbError> {
        let row = sqlx::query(
            r#"
            INSERT INTO tracking.tracking_sessions
                (id, activity_instance_id, user_id, started_at, completed_at,
                 point_count, total_distance_meters, total_duration_seconds)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING
                id, activity_instance_id, user_id, started_at, completed_at,
                point_count, total_distance_meters, total_duration_seconds
            "#,
        )
        .bind(session.id.0)
        .bind(session.activity_instance_id.0)
        .bind(session.user_id.0)
        .bind(session.started_at)
        .bind(session.completed_at)
        .bind(session.point_count as i64)
        .bind(session.total_distance_meters)
        .bind(session.total_duration_seconds)
        .fetch_one(self.pool.inner())
        .await?;

        Ok(map_session_row(&row))
    }

    /// Bulk-insert tracking points into `tracking.tracking_points`.
    ///
    /// Builds a single multi-row `INSERT` statement for efficiency.
    /// The PostGIS `location` column is populated via
    /// `ST_SetSRID(ST_MakePoint(lon, lat, COALESCE(alt, 0)), 4326)`.
    ///
    /// Returns the number of rows inserted.
    async fn insert_points(&self, points: &[TrackingPoint]) -> Result<u64, DbError> {
        if points.is_empty() {
            return Ok(0);
        }

        // Each row binds 14 positional parameters:
        //   session_id, activity_id, user_id, timestamp,
        //   longitude, latitude, altitude,
        //   speed, heading, accuracy,
        //   heart_rate, cadence, power, extra
        const PARAMS_PER_ROW: usize = 14;

        let mut sql = String::from(
            "INSERT INTO tracking.tracking_points \
             (session_id, activity_id, user_id, timestamp, location, \
              speed, heading, accuracy, heart_rate, cadence, power, extra) \
             VALUES ",
        );

        for i in 0..points.len() {
            if i > 0 {
                sql.push_str(", ");
            }
            let b = i * PARAMS_PER_ROW + 1; // 1-based parameter index
            write!(
                sql,
                "(${}, ${}, ${}, ${}, \
                 ST_SetSRID(ST_MakePoint(${}, ${}, ${}), 4326)::geometry(PointZ, 4326), \
                 ${}, ${}, ${}, ${}, ${}, ${}, ${})",
                b,
                b + 1,
                b + 2,
                b + 3,
                b + 4,
                b + 5,
                b + 6,
                b + 7,
                b + 8,
                b + 9,
                b + 10,
                b + 11,
                b + 12,
                b + 13,
            )
            .expect("write to String is infallible");
        }

        let mut query = sqlx::query(&sql);

        for p in points {
            query = query
                .bind(p.session_id.0)
                .bind(p.activity_id.0)
                .bind(p.user_id.0)
                .bind(p.timestamp)
                .bind(p.longitude)
                .bind(p.latitude)
                .bind(p.altitude.unwrap_or(0.0))
                .bind(p.speed)
                .bind(p.heading)
                .bind(p.accuracy)
                .bind(p.heart_rate.map(|v| v as i16))
                .bind(p.cadence.map(|v| v as i16))
                .bind(p.power.map(|v| v as i16))
                .bind(p.extra.clone());
        }

        let result = query.execute(self.pool.inner()).await?;
        Ok(result.rows_affected())
    }

    /// Look up a tracking session by its unique identifier.
    ///
    /// Returns `None` when no session with the given ID exists.
    async fn find_session_by_id(
        &self,
        id: TrackingSessionId,
    ) -> Result<Option<TrackingSession>, DbError> {
        let row = sqlx::query(
            r#"
            SELECT id, activity_instance_id, user_id, started_at, completed_at,
                   point_count, total_distance_meters, total_duration_seconds
            FROM tracking.tracking_sessions
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        Ok(row.as_ref().map(map_session_row))
    }

    /// Retrieve all points for a session ordered by timestamp.
    async fn find_points_by_session(
        &self,
        id: TrackingSessionId,
    ) -> Result<Vec<TrackingPoint>, DbError> {
        let rows = sqlx::query(
            r#"
            SELECT session_id, activity_id, user_id, timestamp,
                   ST_Y(location) AS latitude, ST_X(location) AS longitude, ST_Z(location) AS altitude,
                   speed, heading, accuracy, heart_rate, cadence, power, extra
            FROM tracking.tracking_points
            WHERE session_id = $1
            ORDER BY timestamp ASC
            "#,
        )
        .bind(id.0)
        .fetch_all(self.pool.inner())
        .await?;

        rows.iter().map(map_point_row).collect()
    }

    /// Retrieve completed sessions for an activity instance ordered by completion time.
    async fn find_completed_sessions_by_activity_instance(
        &self,
        activity_instance_id: ActivityInstanceId,
    ) -> Result<Vec<TrackingSession>, DbError> {
        let rows = sqlx::query(
            r#"
            SELECT id, activity_instance_id, user_id, started_at, completed_at,
                   point_count, total_distance_meters, total_duration_seconds
            FROM tracking.tracking_sessions
            WHERE activity_instance_id = $1
              AND completed_at IS NOT NULL
            ORDER BY completed_at ASC
            "#,
        )
        .bind(activity_instance_id.0)
        .fetch_all(self.pool.inner())
        .await?;

        Ok(rows.iter().map(map_session_row).collect())
    }

    /// Mark a tracking session as completed by setting `completed_at = NOW()`.
    async fn complete_session(&self, id: TrackingSessionId) -> Result<(), DbError> {
        let result =
            sqlx::query("UPDATE tracking.tracking_sessions SET completed_at = NOW() WHERE id = $1")
                .bind(id.0)
                .execute(self.pool.inner())
                .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!(
                "tracking session {id} not found"
            )));
        }
        Ok(())
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// Map a `sqlx::PgRow` to a [`TrackingSession`].
fn map_session_row(row: &sqlx::postgres::PgRow) -> TrackingSession {
    TrackingSession {
        id: TrackingSessionId(row.get("id")),
        activity_instance_id: ActivityInstanceId(row.get("activity_instance_id")),
        user_id: UserId(row.get("user_id")),
        started_at: row.get("started_at"),
        completed_at: row.get("completed_at"),
        point_count: row.get::<i64, _>("point_count") as u64,
        total_distance_meters: row.get("total_distance_meters"),
        total_duration_seconds: row.get("total_duration_seconds"),
    }
}

/// Map a `sqlx::PgRow` to a [`TrackingPoint`].
fn map_point_row(row: &sqlx::postgres::PgRow) -> Result<TrackingPoint, DbError> {
    Ok(TrackingPoint {
        session_id: TrackingSessionId(row.try_get("session_id")?),
        activity_id: ActivityInstanceId(row.try_get("activity_id")?),
        user_id: UserId(row.try_get("user_id")?),
        timestamp: row.try_get("timestamp")?,
        latitude: row.try_get("latitude")?,
        longitude: row.try_get("longitude")?,
        altitude: row.try_get("altitude")?,
        speed: row.try_get("speed")?,
        heading: row.try_get("heading")?,
        accuracy: row.try_get("accuracy")?,
        heart_rate: row
            .try_get::<Option<i16>, _>("heart_rate")?
            .map(|v| v as u16),
        cadence: row.try_get::<Option<i16>, _>("cadence")?.map(|v| v as u16),
        power: row.try_get::<Option<i16>, _>("power")?.map(|v| v as u16),
        extra: row.try_get("extra")?,
    })
}
