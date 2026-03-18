//! Route handlers for the maps module: routes, POIs, and geofence checks.

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use ool_db::DbError;
use ool_domain::activity::ActivityId;
use ool_maps::error::MapsError;
use ool_maps::geo::haversine_distance;
use ool_maps::handlers::{
    CreatePoiRequest, CreateRouteRequest, GeoPointDto, GeofenceCheckRequest, GeofenceCheckResponse,
    PoiResponse, RouteResponse,
};
use ool_maps::types::{GeoPoint, NewRoute, RouteId};

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

#[allow(dead_code)]
fn internal_error(e: impl std::fmt::Display) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
}

/// Map a [`MapsError`] to the appropriate HTTP status code and JSON body.
fn maps_error(e: MapsError) -> ApiError {
    let (status, msg) = match &e {
        MapsError::RouteNotFound(_) | MapsError::PoiNotFound(_) => {
            (StatusCode::NOT_FOUND, e.to_string())
        }
        MapsError::InvalidGeometry(_) => (StatusCode::BAD_REQUEST, e.to_string()),
        MapsError::Database(DbError::NotFound(_)) => (StatusCode::NOT_FOUND, e.to_string()),
        MapsError::Database(DbError::CheckViolation(_))
        | MapsError::Database(DbError::ForeignKeyViolation(_)) => {
            (StatusCode::BAD_REQUEST, e.to_string())
        }
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Build the `/maps` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/routes", post(create_route))
        .route("/routes/{route_id}", get(get_route))
        .route("/pois", post(create_poi))
        .route("/pois/nearby", get(find_nearby_pois))
        .route("/geofence/check", post(check_geofence))
}

// ── Helpers ─────────────────────────────────────────────────────────────

fn geo_point_to_dto(p: &GeoPoint) -> GeoPointDto {
    GeoPointDto {
        lat: p.lat,
        lon: p.lon,
    }
}

fn dto_to_geo_point(d: &GeoPointDto) -> GeoPoint {
    GeoPoint::new(d.lat, d.lon)
}

// ── Nearby POIs query (flat for query-string compatibility) ─────────────

/// Flat query parameters for the nearby-POIs search endpoint.
#[derive(Debug, Deserialize)]
struct NearbyPoisQuery {
    /// Center latitude.
    lat: f64,
    /// Center longitude.
    lon: f64,
    /// Search radius in meters.
    radius_meters: f64,
    /// Maximum number of results (defaults to 50).
    limit: Option<u32>,
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /maps/routes` — create a new geographic route.
///
/// Requires authentication. Converts the incoming waypoint DTOs to domain
/// `GeoPoint`s, delegates to `MapsService::create_route`, and returns the
/// full route representation.
async fn create_route(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<CreateRouteRequest>,
) -> Result<Json<RouteResponse>, ApiError> {
    let new_route = NewRoute {
        name: body.name,
        description: body.description,
        activity_id: body.activity_id.map(ActivityId),
        waypoints: body.waypoints.iter().map(dto_to_geo_point).collect(),
    };

    let route = state
        .maps
        .create_route(auth.user_id, new_route)
        .await
        .map_err(maps_error)?;

    Ok(Json(RouteResponse {
        id: route.id.into_inner(),
        name: route.name,
        description: route.description,
        activity_id: route.activity_id.map(|a| a.0),
        waypoints: route.waypoints.iter().map(geo_point_to_dto).collect(),
        total_distance_meters: route.total_distance_meters,
        created_by: route.created_by.0,
        created_at: route.created_at,
    }))
}

/// `GET /maps/routes/{route_id}` — retrieve a route by ID.
///
/// No authentication required. Returns 404 if the route does not exist.
async fn get_route(
    State(state): State<SharedState>,
    Path(route_id): Path<Uuid>,
) -> Result<Json<RouteResponse>, ApiError> {
    let route = state
        .maps
        .get_route(RouteId::from(route_id))
        .await
        .map_err(maps_error)?;

    Ok(Json(RouteResponse {
        id: route.id.into_inner(),
        name: route.name,
        description: route.description,
        activity_id: route.activity_id.map(|a| a.0),
        waypoints: route.waypoints.iter().map(geo_point_to_dto).collect(),
        total_distance_meters: route.total_distance_meters,
        created_by: route.created_by.0,
        created_at: route.created_at,
    }))
}

/// `POST /maps/pois` — create a new point of interest.
///
/// Requires authentication. Validates the location coordinates and
/// persists the POI.
async fn create_poi(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<CreatePoiRequest>,
) -> Result<(StatusCode, Json<PoiResponse>), ApiError> {
    let location = dto_to_geo_point(&body.location);

    let poi = state
        .maps
        .create_poi(
            auth.user_id,
            body.name,
            body.description,
            location,
            body.poi_type,
        )
        .await
        .map_err(maps_error)?;

    Ok((
        StatusCode::CREATED,
        Json(PoiResponse {
            id: poi.id.into_inner(),
            name: poi.name,
            description: poi.description,
            location: geo_point_to_dto(&poi.location),
            poi_type: poi.poi_type,
            created_by: poi.created_by.0,
            created_at: poi.created_at,
        }),
    ))
}

/// `GET /maps/pois/nearby` — find points of interest near a location.
///
/// Accepts flat query parameters (`lat`, `lon`, `radius_meters`, `limit`).
/// No authentication required.
async fn find_nearby_pois(
    State(state): State<SharedState>,
    Query(q): Query<NearbyPoisQuery>,
) -> Result<Json<Vec<PoiResponse>>, ApiError> {
    let center = GeoPoint::new(q.lat, q.lon);
    let limit = q.limit.unwrap_or(50);

    let pois = state
        .maps
        .find_nearby_pois(center, q.radius_meters, limit)
        .await
        .map_err(maps_error)?;

    let response: Vec<PoiResponse> = pois
        .into_iter()
        .map(|poi| PoiResponse {
            id: poi.id.into_inner(),
            name: poi.name,
            description: poi.description,
            location: geo_point_to_dto(&poi.location),
            poi_type: poi.poi_type,
            created_by: poi.created_by.0,
            created_at: poi.created_at,
        })
        .collect();

    Ok(Json(response))
}

/// `POST /maps/geofence/check` — check whether a point is inside a geofence.
///
/// No authentication required. Returns whether the point is inside and
/// the distance to the geofence center.
async fn check_geofence(
    Json(body): Json<GeofenceCheckRequest>,
) -> Result<Json<GeofenceCheckResponse>, ApiError> {
    let point = dto_to_geo_point(&body.point);
    let center = dto_to_geo_point(&body.center);

    let distance_meters = haversine_distance(&point, &center);
    let inside = distance_meters <= body.radius_meters;

    Ok(Json(GeofenceCheckResponse {
        inside,
        distance_meters,
    }))
}
