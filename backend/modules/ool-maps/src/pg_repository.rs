//! PostgreSQL-backed implementation of [`MapsRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `maps` schema.
//! Route geometry is stored as PostGIS `LineStringZ` and serialised
//! through GeoJSON for transport between Rust and the database.

use chrono::{DateTime, Utc};
use ool_db::DbError;
use ool_db::pool::DbPool;
use ool_domain::activity::ActivityId;
use ool_domain::user::UserId;
use sqlx::Row;
use uuid::Uuid;

use crate::repository::MapsRepository;
use crate::types::{GeoPoint, PoiId, PoiType, PointOfInterest, Route, RouteId};

/// PostgreSQL implementation of the [`MapsRepository`] trait.
///
/// Operates against the `maps.routes` and `maps.checkpoints` tables
/// using `sqlx::PgPool`.  Route geometry is persisted as PostGIS
/// `LineStringZ` and converted via GeoJSON on the boundary.
pub struct PgMapsRepository {
    /// The connection pool used for all database operations.
    pool: DbPool,
}

impl PgMapsRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// Build a GeoJSON `LineString` from a slice of [`GeoPoint`]s.
///
/// Each coordinate triple is `[lon, lat, 0]` (altitude placeholder).
fn waypoints_to_geojson(waypoints: &[GeoPoint]) -> String {
    let coords: Vec<String> = waypoints
        .iter()
        .map(|p| format!("[{},{},0]", p.lon, p.lat))
        .collect();
    format!(
        r#"{{"type":"LineString","coordinates":[{}]}}"#,
        coords.join(",")
    )
}

/// Parse a GeoJSON geometry string into a list of [`GeoPoint`]s.
///
/// Expects a `LineString` with `[lon, lat, ...]` coordinate arrays.
fn geojson_to_waypoints(geojson: &str) -> Result<Vec<GeoPoint>, DbError> {
    let val: serde_json::Value = serde_json::from_str(geojson)
        .map_err(|e| DbError::Query(format!("invalid GeoJSON: {e}")))?;

    let coords = val
        .get("coordinates")
        .and_then(|c| c.as_array())
        .ok_or_else(|| DbError::Query("GeoJSON missing coordinates array".into()))?;

    coords
        .iter()
        .map(|c| {
            let arr = c
                .as_array()
                .ok_or_else(|| DbError::Query("coordinate is not an array".into()))?;
            let lon = arr
                .first()
                .and_then(|v| v.as_f64())
                .ok_or_else(|| DbError::Query("missing longitude".into()))?;
            let lat = arr
                .get(1)
                .and_then(|v| v.as_f64())
                .ok_or_else(|| DbError::Query("missing latitude".into()))?;
            Ok(GeoPoint::new(lat, lon))
        })
        .collect()
}

/// Build the `properties` JSONB value for a route.
///
/// Packs `description` and `created_by` into a JSON object since these
/// fields have no dedicated columns in `maps.routes`.
fn route_properties(description: &Option<String>, created_by: UserId) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    if let Some(desc) = description {
        map.insert(
            "description".into(),
            serde_json::Value::String(desc.clone()),
        );
    }
    map.insert(
        "created_by".into(),
        serde_json::Value::String(created_by.0.to_string()),
    );
    serde_json::Value::Object(map)
}

/// Map a [`sqlx::postgres::PgRow`] from `maps.routes` into a [`Route`].
///
/// Expects the query to alias `ST_AsGeoJSON(geometry)` as `geojson`.
fn map_route_row(row: &sqlx::postgres::PgRow) -> Result<Route, DbError> {
    let geojson: String = row.try_get("geojson")?;
    let waypoints = geojson_to_waypoints(&geojson)?;

    let properties: serde_json::Value = row.try_get("properties")?;

    let description = properties
        .get("description")
        .and_then(|v| v.as_str())
        .map(String::from);

    let created_by = properties
        .get("created_by")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .map(UserId)
        .unwrap_or_else(|| UserId(Uuid::nil()));

    let activity_id: Option<Uuid> = row.try_get("activity_def_id")?;

    Ok(Route {
        id: RouteId(row.try_get::<Uuid, _>("id")?),
        name: row.try_get("name")?,
        description,
        activity_id: activity_id.map(ActivityId),
        waypoints,
        total_distance_meters: row.try_get("distance_meters")?,
        created_by,
        created_at: row.try_get::<DateTime<Utc>, _>("created_at")?,
    })
}

/// Encode a [`PoiType`] as an integer for the `sequence_order` column.
fn poi_type_to_sequence(poi_type: &PoiType) -> i32 {
    match poi_type {
        PoiType::Checkpoint => 0,
        PoiType::Start => 1,
        PoiType::Finish => 2,
        PoiType::WaterStation => 3,
        PoiType::Medical => 4,
        PoiType::Custom(_) => 5,
    }
}

/// Decode a `sequence_order` integer back to a [`PoiType`].
fn sequence_to_poi_type(seq: i32) -> PoiType {
    match seq {
        0 => PoiType::Checkpoint,
        1 => PoiType::Start,
        2 => PoiType::Finish,
        3 => PoiType::WaterStation,
        4 => PoiType::Medical,
        _ => PoiType::Custom("custom".into()),
    }
}

/// Map a [`sqlx::postgres::PgRow`] from `maps.checkpoints` into a [`PointOfInterest`].
///
/// The query must alias `ST_X(location)` as `lon` and `ST_Y(location)` as `lat`.
fn map_poi_row(row: &sqlx::postgres::PgRow) -> Result<PointOfInterest, DbError> {
    let lon: f64 = row.try_get("lon")?;
    let lat: f64 = row.try_get("lat")?;
    let seq: i32 = row.try_get("sequence_order")?;

    Ok(PointOfInterest {
        id: PoiId(row.try_get::<Uuid, _>("id")?),
        name: row.try_get("name")?,
        description: None, // not stored in `maps.checkpoints`
        location: GeoPoint::new(lat, lon),
        poi_type: sequence_to_poi_type(seq),
        created_by: UserId(Uuid::nil()), // not stored in `maps.checkpoints`
        created_at: row.try_get::<DateTime<Utc>, _>("created_at")?,
    })
}

// ── Trait Implementation ───────────────────────────────────────────────

impl MapsRepository for PgMapsRepository {
    /// Insert a new route into `maps.routes`.
    ///
    /// Waypoints are converted to a GeoJSON `LineString` and stored via
    /// `ST_GeomFromGeoJSON`.  Description and `created_by` are packed into
    /// the `properties` JSONB column.
    async fn create_route(&self, route: &Route) -> Result<Route, DbError> {
        let geojson = waypoints_to_geojson(&route.waypoints);
        let properties = route_properties(&route.description, route.created_by);
        let mut tx = self.pool.inner().begin().await?;

        if let Some(activity_id) = route.activity_id {
            let maybe_activity = sqlx::query(
                r#"
                SELECT route_id
                FROM activity.activity_definitions
                WHERE id = $1
                FOR UPDATE
                "#,
            )
            .bind(activity_id.0)
            .fetch_optional(&mut *tx)
            .await?;

            let Some(activity_row) = maybe_activity else {
                return Err(DbError::NotFound(format!(
                    "activity definition {} not found",
                    activity_id
                )));
            };

            let linked_route_id = activity_row.try_get::<Option<Uuid>, _>("route_id")?;
            if let Some(existing_route_id) = linked_route_id {
                return Err(DbError::CheckViolation(format!(
                    "activity definition {} is already linked to route {existing_route_id}",
                    activity_id
                )));
            }
        }

        let row = sqlx::query(
            r#"
            INSERT INTO maps.routes
                (id, activity_def_id, name, geometry, distance_meters,
                 properties, created_at, updated_at)
            VALUES
                ($1, $2, $3,
                 ST_SetSRID(ST_GeomFromGeoJSON($4), 4326),
                 $5, $6, NOW(), NOW())
            RETURNING
                id, activity_def_id, name,
                ST_AsGeoJSON(geometry) AS geojson,
                distance_meters, properties, created_at, updated_at
            "#,
        )
        .bind(route.id.0)
        .bind(route.activity_id.map(|a| a.0))
        .bind(&route.name)
        .bind(&geojson)
        .bind(route.total_distance_meters)
        .bind(&properties)
        .fetch_one(&mut *tx)
        .await?;

        if let Some(activity_id) = route.activity_id {
            sqlx::query(
                r#"
                UPDATE activity.activity_definitions
                SET route_id = $1, updated_at = NOW()
                WHERE id = $2
                "#,
            )
            .bind(route.id.0)
            .bind(activity_id.0)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        map_route_row(&row)
    }

    /// Look up a route by its primary key.
    ///
    /// Returns `Ok(None)` when no matching row exists.
    async fn find_route_by_id(&self, id: RouteId) -> Result<Option<Route>, DbError> {
        let maybe_row = sqlx::query(
            r#"
            SELECT id, activity_def_id, name,
                   ST_AsGeoJSON(geometry) AS geojson,
                   distance_meters, properties, created_at, updated_at
            FROM maps.routes
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        match maybe_row {
            Some(row) => Ok(Some(map_route_row(&row)?)),
            None => Ok(None),
        }
    }

    /// Insert a new point of interest into `maps.checkpoints`.
    ///
    /// The `location` is stored via `ST_SetSRID(ST_MakePoint(lon, lat), 4326)`
    /// and `poi_type` is encoded into `sequence_order`.
    async fn create_poi(&self, poi: &PointOfInterest) -> Result<PointOfInterest, DbError> {
        let seq = poi_type_to_sequence(&poi.poi_type);

        let row = sqlx::query(
            r#"
            INSERT INTO maps.checkpoints
                (id, route_id, name, location, radius_meters,
                 sequence_order, created_at)
            VALUES
                ($1, NULL, $2,
                 ST_SetSRID(ST_MakePoint($3, $4), 4326),
                 0, $5, NOW())
            RETURNING
                id, name,
                ST_X(location) AS lon, ST_Y(location) AS lat,
                sequence_order, created_at
            "#,
        )
        .bind(poi.id.0)
        .bind(&poi.name)
        .bind(poi.location.lon)
        .bind(poi.location.lat)
        .bind(seq)
        .fetch_one(self.pool.inner())
        .await?;

        // Preserve fields that are not stored in the database.
        let mut result = map_poi_row(&row)?;
        result.description = poi.description.clone();
        result.created_by = poi.created_by;
        result.poi_type = poi.poi_type.clone();
        Ok(result)
    }

    /// Find points of interest within `radius_meters` of `center`.
    ///
    /// Uses `ST_DWithin` on the geography cast for accurate meter-based
    /// distance filtering and orders results by proximity.
    async fn find_pois_near(
        &self,
        center: &GeoPoint,
        radius_meters: f64,
        limit: u32,
    ) -> Result<Vec<PointOfInterest>, DbError> {
        let rows = sqlx::query(
            r#"
            SELECT id, name,
                   ST_X(location) AS lon, ST_Y(location) AS lat,
                   sequence_order, created_at
            FROM maps.checkpoints
            WHERE ST_DWithin(
                location::geography,
                ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography,
                $3
            )
            ORDER BY ST_Distance(
                location::geography,
                ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography
            )
            LIMIT $4
            "#,
        )
        .bind(center.lon)
        .bind(center.lat)
        .bind(radius_meters)
        .bind(limit as i64)
        .fetch_all(self.pool.inner())
        .await?;

        rows.iter().map(map_poi_row).collect()
    }
}
