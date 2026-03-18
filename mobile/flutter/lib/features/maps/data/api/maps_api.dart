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
          'waypoints': waypoints
              .map((point) => {'lat': point[1], 'lon': point[0]})
              .toList(),
        },
      );
      return MapRoute.fromJson(_normalizeRoute(response.data!));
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
      return MapRoute.fromJson(_normalizeRoute(response.data!));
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
      final response = await _dio.get<List<dynamic>>(
        '/maps/pois/nearby',
        queryParameters: {
          'lat': latitude,
          'lon': longitude,
          'radius_meters': radiusMeters,
        },
      );
      return (response.data ?? [])
          .cast<Map<String, dynamic>>()
          .map(_normalizePoi)
          .map(PointOfInterest.fromJson)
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
    required double centerLatitude,
    required double centerLongitude,
    required double radiusMeters,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/maps/geofence/check',
        data: {
          'point': {
            'lat': latitude,
            'lon': longitude,
          },
          'center': {
            'lat': centerLatitude,
            'lon': centerLongitude,
          },
          'radius_meters': radiusMeters,
        },
      );
      return GeoFenceResult.fromJson(_normalizeGeofence(response.data!));
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Map<String, dynamic> _normalizeRoute(Map<String, dynamic> json) {
    final waypoints = (json['waypoints'] as List<dynamic>? ?? [])
        .map((point) {
          if (point is List<dynamic>) {
            return [
              (point[0] as num).toDouble(),
              (point[1] as num).toDouble(),
            ];
          }

          final pointMap = point as Map<String, dynamic>;
          return [
            (pointMap['lon'] as num).toDouble(),
            (pointMap['lat'] as num).toDouble(),
          ];
        })
        .toList();

    return {
      'id': json['id'],
      'name': json['name'],
      'waypoints': waypoints,
      'distance_meters': json['total_distance_meters'],
      'created_at': json['created_at'],
    };
  }

  Map<String, dynamic> _normalizePoi(Map<String, dynamic> json) {
    final location = json['location'] as Map<String, dynamic>;

    return {
      'id': json['id'],
      'name': json['name'],
      'type': _normalizePoiType(json['poi_type']),
      'latitude': location['lat'],
      'longitude': location['lon'],
    };
  }

  String _normalizePoiType(dynamic value) {
    if (value is String) {
      return value;
    }

    if (value is Map<String, dynamic>) {
      final type = value['type']?.toString();
      final customValue = value['value']?.toString();
      if (type == 'custom' && customValue != null && customValue.isNotEmpty) {
        return customValue;
      }
      if (type != null) {
        return type;
      }
    }

    return 'place';
  }

  Map<String, dynamic> _normalizeGeofence(Map<String, dynamic> json) {
    return {
      'inside': json['inside'],
      'distance_to_edge': json['distance_meters'],
    };
  }
}
