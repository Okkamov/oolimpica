import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:latlong2/latlong.dart';

part 'map_models.freezed.dart';
part 'map_models.g.dart';

@freezed
class MapRoute with _$MapRoute {
  const factory MapRoute({
    required String id,
    required String name,
    @JsonKey(fromJson: _waypointsFromJson, toJson: _waypointsToJson)
    required List<LatLng> waypoints,
    @JsonKey(name: 'distance_meters') @Default(0.0) double distanceMeters,
    @JsonKey(name: 'created_at') String? createdAt,
  }) = _MapRoute;

  factory MapRoute.fromJson(Map<String, dynamic> json) =>
      _$MapRouteFromJson(json);
}

@freezed
class PointOfInterest with _$PointOfInterest {
  const factory PointOfInterest({
    required String id,
    required String name,
    required String type,
    required double latitude,
    required double longitude,
  }) = _PointOfInterest;

  factory PointOfInterest.fromJson(Map<String, dynamic> json) =>
      _$PointOfInterestFromJson(json);
}

@freezed
class GeoPoint with _$GeoPoint {
  const factory GeoPoint({
    required double latitude,
    required double longitude,
  }) = _GeoPoint;

  factory GeoPoint.fromJson(Map<String, dynamic> json) =>
      _$GeoPointFromJson(json);
}

@freezed
class GeoFenceResult with _$GeoFenceResult {
  const factory GeoFenceResult({
    required bool inside,
    @JsonKey(name: 'distance_to_edge') @Default(0.0) double distanceToEdge,
  }) = _GeoFenceResult;

  factory GeoFenceResult.fromJson(Map<String, dynamic> json) =>
      _$GeoFenceResultFromJson(json);
}

// ---------------------------------------------------------------------------
// LatLng JSON helpers
// ---------------------------------------------------------------------------

List<LatLng> _waypointsFromJson(List<dynamic> json) {
  return json.map((e) {
    final coords = e as List<dynamic>;
    return LatLng(
      (coords[1] as num).toDouble(),
      (coords[0] as num).toDouble(),
    );
  }).toList();
}

List<List<double>> _waypointsToJson(List<LatLng> waypoints) {
  return waypoints
      .map((w) => [w.longitude, w.latitude])
      .toList();
}
