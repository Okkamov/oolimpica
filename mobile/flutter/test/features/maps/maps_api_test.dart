import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/maps/data/api/maps_api.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late MapsApi api;

  setUp(() {
    mockDio = MockDio();
    api = MapsApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  group('MapsApi', () {
    test('createRoute returns MapRoute', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/maps/routes',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'r1',
            'name': 'Park Loop',
            'waypoints': [
              {'lat': 40.71, 'lon': -74.0},
              {'lat': 40.72, 'lon': -74.01},
            ],
            'total_distance_meters': 1500.0,
            'created_at': '2026-02-07T10:00:00Z',
          },
          statusCode: 201,
          requestOptions: RequestOptions(path: '/maps/routes'),
        ),
      );

      final route = await api.createRoute(
        name: 'Park Loop',
        waypoints: [
          [-74.0, 40.71],
          [-74.01, 40.72],
        ],
      );

      expect(route.id, 'r1');
      expect(route.name, 'Park Loop');
      expect(route.waypoints.length, 2);
      expect(route.distanceMeters, 1500.0);
    });

    test('getRoute returns MapRoute', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>(
          '/maps/routes/r1',
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'r1',
            'name': 'Trail',
            'waypoints': [
              {'lat': 40.71, 'lon': -74.0},
            ],
            'total_distance_meters': 500.0,
          },
          statusCode: 200,
          requestOptions: RequestOptions(path: '/maps/routes/r1'),
        ),
      );

      final route = await api.getRoute('r1');
      expect(route.id, 'r1');
      expect(route.name, 'Trail');
    });

    test('nearbyPois returns list of PointOfInterest', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/maps/pois/nearby',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [
            {
              'id': 'p1',
              'name': 'Cafe',
              'poi_type': {'type': 'custom', 'value': 'restaurant'},
              'location': {'lat': 40.71, 'lon': -74.0},
            },
            {
              'id': 'p2',
              'name': 'Park',
              'poi_type': {'type': 'checkpoint'},
              'location': {'lat': 40.72, 'lon': -74.01},
            },
          ],
          statusCode: 200,
          requestOptions: RequestOptions(path: '/maps/pois/nearby'),
        ),
      );

      final pois = await api.nearbyPois(
        latitude: 40.71,
        longitude: -74.0,
        radiusMeters: 1000,
      );
      expect(pois.length, 2);
      expect(pois.first.name, 'Cafe');
      expect(pois.first.type, 'restaurant');
      expect(pois.last.type, 'checkpoint');
    });

    test('checkGeofence returns GeoFenceResult', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/maps/geofence/check',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'inside': true,
            'distance_meters': 25.0,
          },
          statusCode: 200,
          requestOptions: RequestOptions(path: '/maps/geofence/check'),
        ),
      );

      final result = await api.checkGeofence(
        latitude: 40.71,
        longitude: -74.0,
        centerLatitude: 40.72,
        centerLongitude: -74.01,
        radiusMeters: 100,
      );
      expect(result.inside, true);
      expect(result.distanceToEdge, 25.0);
    });

    test('getRoute throws ApiException on 404', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>(
          '/maps/routes/unknown',
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Not found'},
            statusCode: 404,
            requestOptions: RequestOptions(path: '/maps/routes/unknown'),
          ),
          requestOptions: RequestOptions(path: '/maps/routes/unknown'),
        ),
      );

      expect(
        () => api.getRoute('unknown'),
        throwsA(isA<ApiException>()),
      );
    });

    test('createRoute throws ApiException on error', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/maps/routes',
          data: any(named: 'data'),
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Bad request'},
            statusCode: 400,
            requestOptions: RequestOptions(path: '/maps/routes'),
          ),
          requestOptions: RequestOptions(path: '/maps/routes'),
        ),
      );

      expect(
        () => api.createRoute(name: 'Test', waypoints: []),
        throwsA(isA<ApiException>()),
      );
    });
  });
}
