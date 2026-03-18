import 'package:latlong2/latlong.dart';

class RouteCheckpoint {
  const RouteCheckpoint({
    required this.id,
    required this.name,
    required this.latitude,
    required this.longitude,
    required this.radiusMeters,
    required this.waypointIndex,
    required this.distanceMeters,
  });

  final String id;
  final String name;
  final double latitude;
  final double longitude;
  final double radiusMeters;
  final int waypointIndex;
  final double distanceMeters;

  LatLng get latLng => LatLng(latitude, longitude);

  factory RouteCheckpoint.fromJson(Map<String, dynamic> json) {
    return RouteCheckpoint(
      id: json['id'] as String,
      name: json['name'] as String,
      latitude: (json['latitude'] as num).toDouble(),
      longitude: (json['longitude'] as num).toDouble(),
      radiusMeters: (json['radius_meters'] as num).toDouble(),
      waypointIndex: json['waypoint_index'] as int,
      distanceMeters: (json['distance_meters'] as num).toDouble(),
    );
  }
}

class RouteSectionComparisonContext {
  const RouteSectionComparisonContext({
    required this.routeId,
    required this.routeName,
    required this.waypoints,
    required this.checkpoints,
  });

  final String routeId;
  final String routeName;
  final List<LatLng> waypoints;
  final List<RouteCheckpoint> checkpoints;

  factory RouteSectionComparisonContext.fromJson(Map<String, dynamic> json) {
    final waypoints = (json['waypoints'] as List<dynamic>? ?? [])
        .cast<Map<String, dynamic>>()
        .map(
          (point) => LatLng(
            (point['lat'] as num).toDouble(),
            (point['lon'] as num).toDouble(),
          ),
        )
        .toList();

    final checkpoints = (json['checkpoints'] as List<dynamic>? ?? [])
        .cast<Map<String, dynamic>>()
        .map(RouteCheckpoint.fromJson)
        .toList();

    return RouteSectionComparisonContext(
      routeId: json['route_id'] as String,
      routeName: json['route_name'] as String,
      waypoints: waypoints,
      checkpoints: checkpoints,
    );
  }
}

class RouteSectionComparisonEntry {
  const RouteSectionComparisonEntry({
    required this.sessionId,
    required this.userId,
    required this.displayName,
    required this.rank,
    required this.elapsedSeconds,
  });

  final String sessionId;
  final String userId;
  final String displayName;
  final int rank;
  final double elapsedSeconds;

  factory RouteSectionComparisonEntry.fromJson(Map<String, dynamic> json) {
    return RouteSectionComparisonEntry(
      sessionId: json['session_id'] as String,
      userId: json['user_id'] as String,
      displayName: json['display_name'] as String,
      rank: json['rank'] as int,
      elapsedSeconds: (json['elapsed_seconds'] as num).toDouble(),
    );
  }
}

class RouteSectionComparisonResult {
  const RouteSectionComparisonResult({
    required this.startCheckpoint,
    required this.endCheckpoint,
    required this.entries,
  });

  final RouteCheckpoint startCheckpoint;
  final RouteCheckpoint endCheckpoint;
  final List<RouteSectionComparisonEntry> entries;

  factory RouteSectionComparisonResult.fromJson(Map<String, dynamic> json) {
    final entries = (json['entries'] as List<dynamic>? ?? [])
        .cast<Map<String, dynamic>>()
        .map(RouteSectionComparisonEntry.fromJson)
        .toList();

    return RouteSectionComparisonResult(
      startCheckpoint: RouteCheckpoint.fromJson(
        json['start_checkpoint'] as Map<String, dynamic>,
      ),
      endCheckpoint: RouteCheckpoint.fromJson(
        json['end_checkpoint'] as Map<String, dynamic>,
      ),
      entries: entries,
    );
  }
}
