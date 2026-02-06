//! Repository trait for maps persistence.
//!
//! Defines the data-access interface consumed by [`MapsService`](crate::service::MapsService).
//! Production code provides a real implementation backed by PostgreSQL + PostGIS,
//! while tests use an in-memory mock.

use ool_db::DbError;

use crate::types::{GeoPoint, PointOfInterest, Route, RouteId};

/// Async repository for routes and points of interest.
pub trait MapsRepository: Send + Sync {
    /// Persist a new route.
    fn create_route(
        &self,
        route: &Route,
    ) -> impl std::future::Future<Output = Result<Route, DbError>> + Send;

    /// Look up a route by its unique identifier.
    fn find_route_by_id(
        &self,
        id: RouteId,
    ) -> impl std::future::Future<Output = Result<Option<Route>, DbError>> + Send;

    /// Persist a new point of interest.
    fn create_poi(
        &self,
        poi: &PointOfInterest,
    ) -> impl std::future::Future<Output = Result<PointOfInterest, DbError>> + Send;

    /// Find points of interest within `radius_meters` of `center`,
    /// returning at most `limit` results ordered by distance.
    fn find_pois_near(
        &self,
        center: &GeoPoint,
        radius_meters: f64,
        limit: u32,
    ) -> impl std::future::Future<Output = Result<Vec<PointOfInterest>, DbError>> + Send;
}
