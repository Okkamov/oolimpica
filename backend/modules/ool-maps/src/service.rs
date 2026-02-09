//! Maps service — orchestrates route, POI, and geofence operations.
//!
//! [`MapsService`] sits between the transport layer (handlers) and the
//! persistence layer ([`MapsRepository`]) and contains all business logic
//! for the maps module: input validation, distance computation, and
//! geofence checking.

use chrono::Utc;
use ool_domain::user::UserId;

use crate::error::MapsError;
use crate::geo;
use crate::repository::MapsRepository;
use crate::types::{GeoPoint, Geofence, NewRoute, PoiId, PoiType, PointOfInterest, Route, RouteId};

/// Service for managing routes, points of interest, and geofences.
///
/// Generic over the repository implementation so that production code can
/// inject a real database-backed repo while tests use an in-memory mock.
pub struct MapsService<R: MapsRepository> {
    /// Underlying maps repository.
    repo: R,
}

impl<R: MapsRepository> MapsService<R> {
    /// Create a new `MapsService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Create a new route.
    ///
    /// Validates that:
    /// - The route has at least 2 waypoints.
    /// - All waypoint coordinates are within legal WGS 84 ranges.
    ///
    /// Automatically computes `total_distance_meters` from the waypoints.
    ///
    /// # Errors
    ///
    /// Returns [`MapsError::InvalidGeometry`] if validation fails, or
    /// [`MapsError::Database`] if persistence fails.
    pub async fn create_route(
        &self,
        user_id: UserId,
        new_route: NewRoute,
    ) -> Result<Route, MapsError> {
        // Validate minimum waypoint count.
        if new_route.waypoints.len() < 2 {
            return Err(MapsError::InvalidGeometry(
                "a route must have at least 2 waypoints".into(),
            ));
        }

        // Validate coordinate ranges.
        for (i, wp) in new_route.waypoints.iter().enumerate() {
            wp.validate()
                .map_err(|msg| MapsError::InvalidGeometry(format!("waypoint {i}: {msg}")))?;
        }

        let total_distance_meters = geo::route_total_distance(&new_route.waypoints);

        let route = Route {
            id: RouteId::new(),
            name: new_route.name,
            description: new_route.description,
            activity_id: new_route.activity_id,
            waypoints: new_route.waypoints,
            total_distance_meters,
            created_by: user_id,
            created_at: Utc::now(),
        };

        let persisted = self.repo.create_route(&route).await?;
        Ok(persisted)
    }

    /// Retrieve a route by its identifier.
    ///
    /// # Errors
    ///
    /// Returns [`MapsError::RouteNotFound`] if no route exists with the
    /// given ID, or [`MapsError::Database`] on a persistence failure.
    pub async fn get_route(&self, route_id: RouteId) -> Result<Route, MapsError> {
        self.repo
            .find_route_by_id(route_id)
            .await?
            .ok_or_else(|| MapsError::RouteNotFound(route_id.to_string()))
    }

    /// Create a new point of interest.
    ///
    /// Validates that the location coordinates are within legal WGS 84 ranges.
    ///
    /// # Errors
    ///
    /// Returns [`MapsError::InvalidGeometry`] if the location is invalid, or
    /// [`MapsError::Database`] if persistence fails.
    pub async fn create_poi(
        &self,
        user_id: UserId,
        name: String,
        description: Option<String>,
        location: GeoPoint,
        poi_type: PoiType,
    ) -> Result<PointOfInterest, MapsError> {
        location
            .validate()
            .map_err(|msg| MapsError::InvalidGeometry(format!("POI location: {msg}")))?;

        let poi = PointOfInterest {
            id: PoiId::new(),
            name,
            description,
            location,
            poi_type,
            created_by: user_id,
            created_at: Utc::now(),
        };

        let persisted = self.repo.create_poi(&poi).await?;
        Ok(persisted)
    }

    /// Search for points of interest near a given center point.
    ///
    /// # Errors
    ///
    /// Returns [`MapsError::InvalidGeometry`] if the center point is invalid,
    /// or [`MapsError::Database`] on a persistence failure.
    pub async fn find_nearby_pois(
        &self,
        center: GeoPoint,
        radius_meters: f64,
        limit: u32,
    ) -> Result<Vec<PointOfInterest>, MapsError> {
        center
            .validate()
            .map_err(|msg| MapsError::InvalidGeometry(format!("search center: {msg}")))?;

        let pois = self
            .repo
            .find_pois_near(&center, radius_meters, limit)
            .await?;
        Ok(pois)
    }

    /// Check whether a point lies within a geofence boundary.
    ///
    /// Returns `true` if the point is inside (or on the boundary of) the
    /// geofence, `false` otherwise. This is a pure computation and does
    /// not access the repository.
    pub fn check_geofence(&self, point: &GeoPoint, geofence: &Geofence) -> bool {
        geo::point_in_geofence(point, geofence)
    }
}
