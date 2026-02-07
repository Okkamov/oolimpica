import 'package:flutter_test/flutter_test.dart';
import 'package:latlong2/latlong.dart';
import 'package:oolimpica/features/maps/data/models/map_models.dart';

void main() {
  group('MapRoute', () {
    test('toJson and fromJson roundtrip', () {
      final route = MapRoute(
        id: 'r1',
        name: 'Morning Run',
        waypoints: [
          const LatLng(40.7128, -74.0060),
          const LatLng(40.7138, -74.0050),
          const LatLng(40.7148, -74.0040),
        ],
        distanceMeters: 1234.5,
        createdAt: '2026-02-07T10:00:00Z',
      );

      final json = route.toJson();
      expect(json['name'], 'Morning Run');
      expect(json['distance_meters'], 1234.5);
      // waypoints are stored as [lng, lat] GeoJSON format
      expect((json['waypoints'] as List).length, 3);

      final restored = MapRoute.fromJson(json);
      expect(restored.id, 'r1');
      expect(restored.name, 'Morning Run');
      expect(restored.waypoints.length, 3);
      expect(restored.waypoints.first.latitude, closeTo(40.7128, 0.0001));
      expect(restored.waypoints.first.longitude, closeTo(-74.0060, 0.0001));
      expect(restored.distanceMeters, 1234.5);
      expect(restored.createdAt, '2026-02-07T10:00:00Z');
    });

    test('fromJson with GeoJSON coordinates', () {
      final json = {
        'id': 'r2',
        'name': 'Trail',
        'waypoints': [
          [-74.0, 40.7],
          [-74.1, 40.8],
        ],
        'distance_meters': 500.0,
      };
      final route = MapRoute.fromJson(json);
      expect(route.waypoints.length, 2);
      // GeoJSON: [lng, lat] -> LatLng(lat, lng)
      expect(route.waypoints[0].latitude, closeTo(40.7, 0.01));
      expect(route.waypoints[0].longitude, closeTo(-74.0, 0.01));
    });

    test('defaults for optional fields', () {
      final json = {
        'id': 'r3',
        'name': 'Empty',
        'waypoints': <List<double>>[],
      };
      final route = MapRoute.fromJson(json);
      expect(route.distanceMeters, 0.0);
      expect(route.createdAt, isNull);
      expect(route.waypoints, isEmpty);
    });
  });

  group('PointOfInterest', () {
    test('toJson and fromJson roundtrip', () {
      const poi = PointOfInterest(
        id: 'p1',
        name: 'Central Park',
        type: 'park',
        latitude: 40.7829,
        longitude: -73.9654,
      );
      final json = poi.toJson();
      final restored = PointOfInterest.fromJson(json);
      expect(restored.id, 'p1');
      expect(restored.name, 'Central Park');
      expect(restored.type, 'park');
      expect(restored.latitude, 40.7829);
      expect(restored.longitude, -73.9654);
    });
  });

  group('GeoPoint', () {
    test('toJson and fromJson roundtrip', () {
      const point = GeoPoint(latitude: 51.5074, longitude: -0.1278);
      final json = point.toJson();
      final restored = GeoPoint.fromJson(json);
      expect(restored.latitude, 51.5074);
      expect(restored.longitude, -0.1278);
    });
  });

  group('GeoFenceResult', () {
    test('toJson and fromJson roundtrip', () {
      const result = GeoFenceResult(inside: true, distanceToEdge: 42.5);
      final json = result.toJson();
      expect(json['inside'], true);
      expect(json['distance_to_edge'], 42.5);
      final restored = GeoFenceResult.fromJson(json);
      expect(restored.inside, true);
      expect(restored.distanceToEdge, 42.5);
    });

    test('fromJson with snake_case keys', () {
      final json = {
        'inside': false,
        'distance_to_edge': 100.0,
      };
      final result = GeoFenceResult.fromJson(json);
      expect(result.inside, false);
      expect(result.distanceToEdge, 100.0);
    });

    test('defaults for distance_to_edge', () {
      final json = {'inside': true};
      final result = GeoFenceResult.fromJson(json);
      expect(result.inside, true);
      expect(result.distanceToEdge, 0.0);
    });
  });
}
