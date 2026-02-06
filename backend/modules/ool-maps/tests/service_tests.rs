//! Tests for the maps service with a mock repository.

use std::sync::{Arc, Mutex};

use ool_db::DbError;
use ool_domain::user::UserId;
use ool_maps::geo::haversine_distance;
use ool_maps::repository::MapsRepository;
use ool_maps::service::MapsService;
use ool_maps::types::{
    Geofence, GeofenceId, GeoPoint, NewRoute, PoiType, PointOfInterest, Route, RouteId,
};

// ── Mock repository ─────────────────────────────────────────────────────

/// In-memory mock implementation of [`MapsRepository`].
#[derive(Debug, Clone, Default)]
struct MockMapsRepo {
    routes: Arc<Mutex<Vec<Route>>>,
    pois: Arc<Mutex<Vec<PointOfInterest>>>,
}

impl MapsRepository for MockMapsRepo {
    async fn create_route(&self, route: &Route) -> Result<Route, DbError> {
        let mut routes = self.routes.lock().unwrap();
        routes.push(route.clone());
        Ok(route.clone())
    }

    async fn find_route_by_id(&self, id: RouteId) -> Result<Option<Route>, DbError> {
        let routes = self.routes.lock().unwrap();
        Ok(routes.iter().find(|r| r.id == id).cloned())
    }

    async fn create_poi(&self, poi: &PointOfInterest) -> Result<PointOfInterest, DbError> {
        let mut pois = self.pois.lock().unwrap();
        pois.push(poi.clone());
        Ok(poi.clone())
    }

    async fn find_pois_near(
        &self,
        center: &GeoPoint,
        radius_meters: f64,
        limit: u32,
    ) -> Result<Vec<PointOfInterest>, DbError> {
        let pois = self.pois.lock().unwrap();
        let mut matching: Vec<_> = pois
            .iter()
            .filter(|poi| haversine_distance(&poi.location, center) <= radius_meters)
            .cloned()
            .collect();
        // Sort by distance (ascending).
        matching.sort_by(|a, b| {
            let da = haversine_distance(&a.location, center);
            let db = haversine_distance(&b.location, center);
            da.partial_cmp(&db).unwrap()
        });
        matching.truncate(limit as usize);
        Ok(matching)
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

fn make_new_route(waypoints: Vec<GeoPoint>) -> NewRoute {
    NewRoute {
        name: "Test Route".into(),
        description: Some("A test route".into()),
        activity_id: None,
        waypoints,
    }
}

// ── Route creation tests ────────────────────────────────────────────────

#[test]
fn create_route_succeeds_with_valid_waypoints() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo.clone());
        let user = UserId::new();

        let waypoints = vec![
            GeoPoint::new(0.0, 0.0),
            GeoPoint::new(0.0, 1.0),
            GeoPoint::new(0.0, 2.0),
        ];
        let new_route = make_new_route(waypoints);
        let route = service.create_route(user, new_route).await.unwrap();

        assert_eq!(route.name, "Test Route");
        assert_eq!(route.created_by, user);
        assert_eq!(route.waypoints.len(), 3);
        // Distance should be ≈ 2 × 111,195 m.
        assert!(
            (route.total_distance_meters - 222_390.0).abs() < 300.0,
            "unexpected distance: {}",
            route.total_distance_meters
        );

        // Verify persisted.
        let stored = repo.routes.lock().unwrap();
        assert_eq!(stored.len(), 1);
    });
}

#[test]
fn create_route_fails_with_fewer_than_two_waypoints() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo);
        let user = UserId::new();

        // Zero waypoints.
        let result = service
            .create_route(user, make_new_route(vec![]))
            .await;
        assert!(result.is_err());

        // One waypoint.
        let result = service
            .create_route(user, make_new_route(vec![GeoPoint::new(0.0, 0.0)]))
            .await;
        assert!(result.is_err());
    });
}

#[test]
fn create_route_fails_with_invalid_coordinates() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo);
        let user = UserId::new();

        // Latitude out of range.
        let waypoints = vec![GeoPoint::new(91.0, 0.0), GeoPoint::new(0.0, 0.0)];
        let result = service.create_route(user, make_new_route(waypoints)).await;
        assert!(result.is_err());

        // Longitude out of range.
        let waypoints = vec![GeoPoint::new(0.0, 181.0), GeoPoint::new(0.0, 0.0)];
        let result = service.create_route(user, make_new_route(waypoints)).await;
        assert!(result.is_err());
    });
}

// ── Route retrieval tests ───────────────────────────────────────────────

#[test]
fn get_route_returns_existing_route() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo);
        let user = UserId::new();

        let waypoints = vec![GeoPoint::new(0.0, 0.0), GeoPoint::new(1.0, 1.0)];
        let created = service
            .create_route(user, make_new_route(waypoints))
            .await
            .unwrap();

        let fetched = service.get_route(created.id).await.unwrap();
        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.name, created.name);
    });
}

#[test]
fn get_route_returns_error_for_missing_route() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo);

        let result = service.get_route(RouteId::nil()).await;
        assert!(result.is_err());
    });
}

// ── POI creation tests ──────────────────────────────────────────────────

#[test]
fn create_poi_succeeds() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo.clone());
        let user = UserId::new();

        let poi = service
            .create_poi(
                user,
                "Aid Station".into(),
                Some("Water and snacks".into()),
                GeoPoint::new(48.8566, 2.3522),
                PoiType::WaterStation,
            )
            .await
            .unwrap();

        assert_eq!(poi.name, "Aid Station");
        assert_eq!(poi.poi_type, PoiType::WaterStation);
        assert_eq!(poi.created_by, user);

        // Verify persisted.
        let stored = repo.pois.lock().unwrap();
        assert_eq!(stored.len(), 1);
    });
}

#[test]
fn create_poi_fails_with_invalid_location() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo);
        let user = UserId::new();

        let result = service
            .create_poi(
                user,
                "Bad POI".into(),
                None,
                GeoPoint::new(-91.0, 0.0),
                PoiType::Checkpoint,
            )
            .await;
        assert!(result.is_err());
    });
}

// ── Nearby POI search tests ─────────────────────────────────────────────

#[test]
fn find_nearby_pois_returns_matching() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo);
        let user = UserId::new();

        // Create three POIs at increasing distances from the origin.
        service
            .create_poi(
                user,
                "Close".into(),
                None,
                GeoPoint::new(0.001, 0.0), // ≈111 m
                PoiType::Checkpoint,
            )
            .await
            .unwrap();
        service
            .create_poi(
                user,
                "Medium".into(),
                None,
                GeoPoint::new(0.005, 0.0), // ≈556 m
                PoiType::WaterStation,
            )
            .await
            .unwrap();
        service
            .create_poi(
                user,
                "Far".into(),
                None,
                GeoPoint::new(0.02, 0.0), // ≈2,224 m
                PoiType::Medical,
            )
            .await
            .unwrap();

        // Search within 1 km — should find "Close" and "Medium".
        let results = service
            .find_nearby_pois(GeoPoint::new(0.0, 0.0), 1_000.0, 10)
            .await
            .unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].name, "Close");
        assert_eq!(results[1].name, "Medium");

        // Search with limit 1 — should only return the closest.
        let results = service
            .find_nearby_pois(GeoPoint::new(0.0, 0.0), 1_000.0, 1)
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Close");
    });
}

#[test]
fn find_nearby_pois_empty_when_none_in_range() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMapsRepo::default();
        let service = MapsService::new(repo);
        let user = UserId::new();

        service
            .create_poi(
                user,
                "Far away".into(),
                None,
                GeoPoint::new(10.0, 10.0),
                PoiType::Finish,
            )
            .await
            .unwrap();

        let results = service
            .find_nearby_pois(GeoPoint::new(0.0, 0.0), 100.0, 10)
            .await
            .unwrap();
        assert!(results.is_empty());
    });
}

// ── Geofence check tests ───────────────────────────────────────────────

#[test]
fn check_geofence_inside() {
    let repo = MockMapsRepo::default();
    let service = MapsService::new(repo);

    let gf = Geofence {
        id: GeofenceId::nil(),
        name: "zone".into(),
        center: GeoPoint::new(0.0, 0.0),
        radius_meters: 1_000.0,
        activity_id: None,
    };

    // Point ~111 m from center — inside.
    assert!(service.check_geofence(&GeoPoint::new(0.001, 0.0), &gf));
}

#[test]
fn check_geofence_outside() {
    let repo = MockMapsRepo::default();
    let service = MapsService::new(repo);

    let gf = Geofence {
        id: GeofenceId::nil(),
        name: "zone".into(),
        center: GeoPoint::new(0.0, 0.0),
        radius_meters: 1_000.0,
        activity_id: None,
    };

    // Point ~1,112 m from center — outside.
    assert!(!service.check_geofence(&GeoPoint::new(0.01, 0.0), &gf));
}
