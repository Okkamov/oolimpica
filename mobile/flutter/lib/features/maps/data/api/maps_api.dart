import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/maps/data/models/map_models.dart';

final mapsApiProvider = Provider<MapsApi>((ref) {
  return MapsApi(ref.read(apiClientProvider));
});

class MapsApi {
  MapsApi(this._dio);
  final Dio _dio;

  /// Create a new route.
  Future<MapRoute> createRoute({
    required String name,
    required List<List<double>> waypoints,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/maps/routes',
        data: {
          'name': name,
          'waypoints': {
            'type': 'LineString',
            'coordinates': waypoints,
          },
        },
      );
      return MapRoute.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  /// Get a route by ID.
  Future<MapRoute> getRoute(String routeId) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/maps/routes/$routeId',
      );
      return MapRoute.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  /// Get nearby points of interest.
  Future<List<PointOfInterest>> nearbyPois({
    required double latitude,
    required double longitude,
    required double radiusMeters,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/maps/pois/nearby',
        data: {
          'latitude': latitude,
          'longitude': longitude,
          'radius_meters': radiusMeters,
        },
      );
      final items = response.data!['pois'] as List<dynamic>;
      return items
          .map((e) => PointOfInterest.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  /// Check whether a point is inside a geofence.
  Future<GeoFenceResult> checkGeofence({
    required double latitude,
    required double longitude,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/maps/geofence/check',
        data: {
          'latitude': latitude,
          'longitude': longitude,
        },
      );
      return GeoFenceResult.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }
}
