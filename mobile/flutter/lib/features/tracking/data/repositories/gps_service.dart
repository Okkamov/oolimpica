import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:geolocator/geolocator.dart';
import 'package:oolimpica/features/tracking/data/models/tracking_models.dart';

/// Minimum acceptable accuracy in meters. Points with worse accuracy
/// are discarded.
const double kMinAccuracyMeters = 20.0;

/// Speed threshold (m/s) below which the user is considered stationary.
/// When stationary, position updates are emitted at a reduced rate.
const double kStationarySpeedThreshold = 0.5;

/// When stationary, only emit a position every [kStationaryEmitInterval].
const Duration kStationaryEmitInterval = Duration(seconds: 5);

/// Abstraction over platform location services to allow mocking in tests.
abstract class LocationService {
  Future<bool> isLocationServiceEnabled();
  Future<LocationPermission> checkPermission();
  Future<LocationPermission> requestPermission();
  Future<Position> getCurrentPosition({LocationSettings? locationSettings});
  Stream<Position> getPositionStream({LocationSettings? locationSettings});
}

/// Default implementation delegating to the geolocator package.
class GeolocatorLocationService implements LocationService {
  @override
  Future<bool> isLocationServiceEnabled() =>
      GeolocatorPlatform.instance.isLocationServiceEnabled();

  @override
  Future<LocationPermission> checkPermission() =>
      GeolocatorPlatform.instance.checkPermission();

  @override
  Future<LocationPermission> requestPermission() =>
      GeolocatorPlatform.instance.requestPermission();

  @override
  Future<Position> getCurrentPosition({LocationSettings? locationSettings}) =>
      GeolocatorPlatform.instance.getCurrentPosition(
        locationSettings: locationSettings,
      );

  @override
  Stream<Position> getPositionStream({LocationSettings? locationSettings}) =>
      GeolocatorPlatform.instance.getPositionStream(
        locationSettings: locationSettings,
      );
}

final locationServiceProvider = Provider<LocationService>((ref) {
  return GeolocatorLocationService();
});

final gpsServiceProvider = Provider<GpsService>((ref) {
  return GpsService(ref.read(locationServiceProvider));
});

class GpsService {
  GpsService(this._locationService);

  final LocationService _locationService;

  /// Check and request location permissions. Returns `true` if granted.
  Future<bool> checkPermissions() async {
    final serviceEnabled = await _locationService.isLocationServiceEnabled();
    if (!serviceEnabled) return false;

    var permission = await _locationService.checkPermission();
    if (permission == LocationPermission.denied) {
      permission = await _locationService.requestPermission();
    }
    return permission == LocationPermission.always ||
        permission == LocationPermission.whileInUse;
  }

  /// Get a single high-accuracy position.
  Future<TrackingPoint> getCurrentPosition() async {
    final position = await _locationService.getCurrentPosition(
      locationSettings: const LocationSettings(
        accuracy: LocationAccuracy.best,
      ),
    );
    return _positionToPoint(position);
  }

  /// A 1 Hz position stream with accuracy filtering and stationary detection.
  Stream<TrackingPoint> positionStream() {
    DateTime? lastStationaryEmit;

    return _locationService
        .getPositionStream(
          locationSettings: const LocationSettings(
            accuracy: LocationAccuracy.best,
            distanceFilter: 0,
          ),
        )
        .where((position) => position.accuracy <= kMinAccuracyMeters)
        .where((position) {
      if (position.speed < kStationarySpeedThreshold) {
        final now = DateTime.now();
        if (lastStationaryEmit != null &&
            now.difference(lastStationaryEmit!) < kStationaryEmitInterval) {
          return false;
        }
        lastStationaryEmit = now;
      }
      return true;
    }).map(_positionToPoint);
  }

  TrackingPoint _positionToPoint(Position p) {
    return TrackingPoint(
      timestamp: p.timestamp,
      latitude: p.latitude,
      longitude: p.longitude,
      altitude: p.altitude,
      speed: p.speed,
      heading: p.heading,
      accuracy: p.accuracy,
    );
  }
}
