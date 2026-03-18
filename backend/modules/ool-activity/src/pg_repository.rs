//! PostgreSQL-backed implementation of [`ActivityRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `activity` schema.

use ool_db::pool::DbPool;
use ool_db::{ActivityFilter, ActivityRepository, DbError};
use ool_domain::activity::{
    ActivityDefinition, ActivityDefinitionState, ActivityId, ActivityInstance, ActivityInstanceId,
    ActivityState, NewActivityDefinition, SportId,
};
use ool_domain::user::UserId;
use sqlx::Row;
use uuid::Uuid;

/// PostgreSQL implementation of the [`ActivityRepository`] trait.
///
/// Operates against the `activity.activity_definitions` and
/// `activity.activity_instances` tables using `sqlx::PgPool`.
pub struct PgActivityRepository {
    pool: DbPool,
}

impl PgActivityRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

// ── Helpers ────────────────────────────────────────────────────────────────

/// Serialize a `serde::Serialize` value to its `snake_case` string representation.
///
/// This leverages the `#[serde(rename_all = "snake_case")]` attribute on domain
/// enums so that the DB text columns match the canonical JSON representation.
fn enum_to_text<T: serde::Serialize>(val: &T) -> String {
    // serde_json::to_value produces a Value::String for unit-variant enums.
    serde_json::to_value(val)
        .expect("enum serialization cannot fail")
        .as_str()
        .expect("unit-variant enum serializes to a JSON string")
        .to_owned()
}

/// Deserialize a `snake_case` text value back into a domain enum.
fn text_to_enum<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, DbError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|e| DbError::Query(format!("failed to deserialize enum: {e}")))
}

/// Map a [`sqlx::postgres::PgRow`] to an [`ActivityDefinition`].
fn row_to_definition(row: &sqlx::postgres::PgRow) -> Result<ActivityDefinition, DbError> {
    Ok(ActivityDefinition {
        id: ActivityId(row.try_get::<Uuid, _>("id")?),
        version: row.try_get::<i32, _>("version")? as u32,
        author_id: UserId(row.try_get::<Uuid, _>("author_id")?),
        sport_id: SportId(row.try_get::<Uuid, _>("sport_id")?),
        route_id: row.try_get::<Option<Uuid>, _>("route_id")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
        activity_type: text_to_enum(row.try_get::<&str, _>("activity_type")?)?,
        openness: text_to_enum(row.try_get::<&str, _>("openness")?)?,
        membership_rules: row.try_get::<Option<serde_json::Value>, _>("membership_rules")?,
        locality: text_to_enum(row.try_get::<&str, _>("locality")?)?,
        time_constraint: serde_json::from_value(
            row.try_get::<serde_json::Value, _>("time_constraint")?,
        )
        .map_err(|e| DbError::Query(format!("failed to deserialize time_constraint: {e}")))?,
        roles: serde_json::from_value(row.try_get::<serde_json::Value, _>("roles")?)
            .map_err(|e| DbError::Query(format!("failed to deserialize roles: {e}")))?,
        data_sources: serde_json::from_value(row.try_get::<serde_json::Value, _>("data_sources")?)
            .map_err(|e| DbError::Query(format!("failed to deserialize data_sources: {e}")))?,
        scoring: serde_json::from_value(row.try_get::<serde_json::Value, _>("scoring")?)
            .map_err(|e| DbError::Query(format!("failed to deserialize scoring: {e}")))?,
        additional_settings: row.try_get::<serde_json::Value, _>("additional_settings")?,
        state: text_to_enum(row.try_get::<&str, _>("state")?)?,
        parent_id: row.try_get::<Option<Uuid>, _>("parent_id")?.map(ActivityId),
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

/// Map a [`sqlx::postgres::PgRow`] to an [`ActivityInstance`].
fn row_to_instance(row: &sqlx::postgres::PgRow) -> Result<ActivityInstance, DbError> {
    Ok(ActivityInstance {
        id: ActivityInstanceId(row.try_get::<Uuid, _>("id")?),
        definition_id: ActivityId(row.try_get::<Uuid, _>("definition_id")?),
        state: text_to_enum(row.try_get::<&str, _>("state")?)?,
        started_at: row.try_get("started_at")?,
        completed_at: row.try_get("completed_at")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

// ── Trait Implementation ───────────────────────────────────────────────────

impl ActivityRepository for PgActivityRepository {
    /// Insert a new activity definition in `Draft` state.
    ///
    /// Generates a new `ActivityId` (UUIDv7), sets `version = 1`, and
    /// returns the fully populated row.
    async fn create_definition(
        &self,
        author_id: UserId,
        new: &NewActivityDefinition,
    ) -> Result<ActivityDefinition, DbError> {
        let id = ActivityId::new();
        let mut tx = self.pool.inner().begin().await?;

        if let Some(route_id) = new.route_id {
            let maybe_route = sqlx::query(
                r#"
                SELECT activity_def_id
                FROM maps.routes
                WHERE id = $1
                FOR UPDATE
                "#,
            )
            .bind(route_id)
            .fetch_optional(&mut *tx)
            .await?;

            let Some(route_row) = maybe_route else {
                return Err(DbError::NotFound(format!("route {route_id} not found")));
            };

            let linked_activity_id = route_row.try_get::<Option<Uuid>, _>("activity_def_id")?;
            if let Some(existing_activity_id) = linked_activity_id {
                return Err(DbError::CheckViolation(format!(
                    "route {route_id} is already linked to activity definition {existing_activity_id}"
                )));
            }
        }

        let row = sqlx::query(
            r#"
            INSERT INTO activity.activity_definitions (
                id, version, author_id, sport_id,
                route_id,
                name, description,
                activity_type, openness, locality,
                time_constraint, roles, data_sources, scoring,
                additional_settings, state, parent_id
            )
            VALUES (
                $1, 1, $2, $3,
                $4,
                $5, $6,
                $7, $8, $9,
                $10, $11, $12, $13,
                $14, $15, $16
            )
            RETURNING *
            "#,
        )
        .bind(id.0)
        .bind(author_id.0)
        .bind(new.sport_id.0)
        .bind(new.route_id)
        .bind(&new.name)
        .bind(&new.description)
        .bind(enum_to_text(&new.activity_type))
        .bind(enum_to_text(&new.openness))
        .bind(enum_to_text(&new.locality))
        .bind(
            serde_json::to_value(&new.time_constraint)
                .map_err(|e| DbError::Query(format!("failed to serialize time_constraint: {e}")))?,
        )
        .bind(
            serde_json::to_value(&new.roles)
                .map_err(|e| DbError::Query(format!("failed to serialize roles: {e}")))?,
        )
        .bind(
            serde_json::to_value(&new.data_sources)
                .map_err(|e| DbError::Query(format!("failed to serialize data_sources: {e}")))?,
        )
        .bind(
            serde_json::to_value(&new.scoring)
                .map_err(|e| DbError::Query(format!("failed to serialize scoring: {e}")))?,
        )
        .bind(&new.additional_settings)
        .bind(enum_to_text(&ActivityDefinitionState::Draft))
        .bind(new.parent_id.map(|pid| pid.0))
        .fetch_one(&mut *tx)
        .await?;

        if let Some(route_id) = new.route_id {
            sqlx::query(
                r#"
                UPDATE maps.routes
                SET activity_def_id = $1, updated_at = NOW()
                WHERE id = $2
                "#,
            )
            .bind(id.0)
            .bind(route_id)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        row_to_definition(&row)
    }

    /// Find a single activity definition by its primary key.
    ///
    /// Returns `Ok(None)` when no matching row exists.
    async fn find_definition_by_id(
        &self,
        id: ActivityId,
    ) -> Result<Option<ActivityDefinition>, DbError> {
        let maybe_row = sqlx::query("SELECT * FROM activity.activity_definitions WHERE id = $1")
            .bind(id.0)
            .fetch_optional(self.pool.inner())
            .await?;

        match maybe_row {
            Some(row) => Ok(Some(row_to_definition(&row)?)),
            None => Ok(None),
        }
    }

    /// List activity definitions matching the provided filter.
    ///
    /// Builds a dynamic `WHERE` clause from the non-`None` filter fields and
    /// applies `LIMIT` / `OFFSET` for pagination.
    async fn list_definitions(
        &self,
        filter: &ActivityFilter,
    ) -> Result<Vec<ActivityDefinition>, DbError> {
        // Build the query dynamically so we only include active filters.
        let mut sql = String::from("SELECT * FROM activity.activity_definitions WHERE true");
        let mut bind_idx: u32 = 0;

        // Helper: returns the next positional placeholder ($1, $2, …).
        let mut next_param = || {
            bind_idx += 1;
            format!("${bind_idx}")
        };

        if filter.sport_id.is_some() {
            sql.push_str(&format!(" AND sport_id = {}", next_param()));
        }
        if filter.activity_type.is_some() {
            sql.push_str(&format!(" AND activity_type = {}", next_param()));
        }
        if filter.state.is_some() {
            sql.push_str(&format!(" AND state = {}", next_param()));
        }
        if filter.author_id.is_some() {
            sql.push_str(&format!(" AND author_id = {}", next_param()));
        }

        sql.push_str(" ORDER BY created_at DESC");

        if filter.limit.is_some() {
            sql.push_str(&format!(" LIMIT {}", next_param()));
        }
        if filter.offset.is_some() {
            sql.push_str(&format!(" OFFSET {}", next_param()));
        }

        // Build the query and bind values in the same order they appear.
        let mut query = sqlx::query(&sql);

        if let Some(ref sport_id) = filter.sport_id {
            query = query.bind(sport_id.0);
        }
        if let Some(ref activity_type) = filter.activity_type {
            query = query.bind(enum_to_text(activity_type));
        }
        if let Some(ref state) = filter.state {
            query = query.bind(enum_to_text(state));
        }
        if let Some(ref author_id) = filter.author_id {
            query = query.bind(author_id.0);
        }
        if let Some(limit) = filter.limit {
            query = query.bind(limit);
        }
        if let Some(offset) = filter.offset {
            query = query.bind(offset);
        }

        let rows = query.fetch_all(self.pool.inner()).await?;

        rows.iter().map(row_to_definition).collect()
    }

    /// Update only the `state` (and `updated_at`) of an activity definition.
    ///
    /// This is used for lifecycle transitions (Draft → Published → Deprecated).
    async fn update_definition_state(
        &self,
        id: ActivityId,
        state: ActivityDefinitionState,
    ) -> Result<(), DbError> {
        let result = sqlx::query(
            r#"
            UPDATE activity.activity_definitions
            SET state = $1, updated_at = NOW()
            WHERE id = $2
            "#,
        )
        .bind(enum_to_text(&state))
        .bind(id.0)
        .execute(self.pool.inner())
        .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!(
                "activity definition {id} not found"
            )));
        }

        Ok(())
    }

    /// Create a new activity instance in `Draft` state for the given definition.
    ///
    /// Generates a new `ActivityInstanceId` (UUIDv7) and returns the inserted row.
    async fn create_instance(
        &self,
        definition_id: ActivityId,
    ) -> Result<ActivityInstance, DbError> {
        let id = ActivityInstanceId::new();

        let row = sqlx::query(
            r#"
            INSERT INTO activity.activity_instances (id, definition_id, state)
            VALUES ($1, $2, $3)
            RETURNING *
            "#,
        )
        .bind(id.0)
        .bind(definition_id.0)
        .bind(enum_to_text(&ActivityState::Draft))
        .fetch_one(self.pool.inner())
        .await?;

        row_to_instance(&row)
    }

    async fn find_instance_by_id(
        &self,
        id: ActivityInstanceId,
    ) -> Result<Option<ActivityInstance>, DbError> {
        let maybe_row = sqlx::query("SELECT * FROM activity.activity_instances WHERE id = $1")
            .bind(id.0)
            .fetch_optional(self.pool.inner())
            .await?;

        match maybe_row {
            Some(row) => Ok(Some(row_to_instance(&row)?)),
            None => Ok(None),
        }
    }

    /// Update only the `state` (and `updated_at`) of an activity instance.
    ///
    /// Used to drive instances through the lifecycle state machine.
    async fn update_instance_state(
        &self,
        id: ActivityInstanceId,
        state: ActivityState,
    ) -> Result<(), DbError> {
        let result = sqlx::query(
            r#"
            UPDATE activity.activity_instances
            SET state = $1,
                started_at = CASE
                    WHEN $1 = 'active' AND started_at IS NULL THEN NOW()
                    ELSE started_at
                END,
                completed_at = CASE
                    WHEN $1 = 'completed' THEN NOW()
                    ELSE completed_at
                END,
                updated_at = NOW()
            WHERE id = $2
            "#,
        )
        .bind(enum_to_text(&state))
        .bind(id.0)
        .execute(self.pool.inner())
        .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!(
                "activity instance {id} not found"
            )));
        }

        Ok(())
    }
}
