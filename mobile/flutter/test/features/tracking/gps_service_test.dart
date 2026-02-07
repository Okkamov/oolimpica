import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:geolocator/geolocator.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/features/tracking/data/models/tracking_models.dart';
import 'package:oolimpica/features/tracking/data/repositories/gps_service.dart';

class MockLocationService extends Mock implements LocationService {}

Position _makePosition({
  double latitude = 40.7128,
  double longitude = -74.006,
  double accuracy = 5.0,
  double speed = 3.0,
  double altitude = 10.0,
  double heading = 0.0,
  DateTime? timestamp,
}) {
  return Position(
    latitude: latitude,
    longitude: longitude,
    accuracy: accuracy,
    speed: speed,
    altitude: altitude,
    heading: heading,
    timestamp: timestamp ?? DateTime.utc(2026, 2, 7, 10, 0, 0),
    altitudeAccuracy: 0,
    headingAccuracy: 0,
    speedAccuracy: 0,
  );
}

void main() {
  late MockLocationService mockLocationService;
  late GpsService gpsService;

  setUp(() {
    mockLocationService = MockLocationService();
    gpsService = GpsService(mockLocationService);
  });

  setUpAll(() {
    registerFallbackValue(const LocationSettings());
  });

  group('checkPermissions', () {
    test('returns true when service enabled and permission granted', () async {
      when(() => mockLocationService.isLocationServiceEnabled())
          .thenAnswer((_) async => true);
      when(() => mockLocationService.checkPermission())
          .thenAnswer((_) async => LocationPermission.whileInUse);

      expect(await gpsService.checkPermissions(), true);
    });

    test('returns false when location service disabled', () async {
      when(() => mockLocationService.isLocationServiceEnabled())
          .thenAnswer((_) async => false);

      expect(await gpsService.checkPermissions(), false);
    });

    test('requests permission when denied and returns result', () async {
      when(() => mockLocationService.isLocationServiceEnabled())
          .thenAnswer((_) async => true);
      when(() => mockLocationService.checkPermission())
          .thenAnswer((_) async => LocationPermission.denied);
      when(() => mockLocationService.requestPermission())
          .thenAnswer((_) async => LocationPermission.always);

      expect(await gpsService.checkPermissions(), true);
    });

    test('returns false when permission permanently denied', () async {
      when(() => mockLocationService.isLocationServiceEnabled())
          .thenAnswer((_) async => true);
      when(() => mockLocationService.checkPermission())
          .thenAnswer((_) async => LocationPermission.denied);
      when(() => mockLocationService.requestPermission())
          .thenAnswer((_) async => LocationPermission.deniedForever);

      expect(await gpsService.checkPermissions(), false);
    });
  });

  group('getCurrentPosition', () {
    test('returns TrackingPoint from position', () async {
      when(() => mockLocationService.getCurrentPosition(
            locationSettings: any(named: 'locationSettings'),
          ),).thenAnswer((_) async => _makePosition());

      final point = await gpsService.getCurrentPosition();
      expect(point.latitude, 40.7128);
      expect(point.longitude, -74.006);
      expect(point.speed, 3.0);
      expect(point.altitude, 10.0);
    });
  });

  group('positionStream', () {
    test('emits points from location stream', () async {
      final controller = StreamController<Position>();
      when(() => mockLocationService.getPositionStream(
            locationSettings: any(named: 'locationSettings'),
          ),).thenAnswer((_) => controller.stream);

      final points = <TrackingPoint>[];
      final sub = gpsService.positionStream().listen(points.add);

      controller.add(_makePosition(speed: 2.0));
      controller.add(_makePosition(speed: 3.0, latitude: 40.713));

      await Future<void>.delayed(Duration.zero);
      expect(points.length, 2);
      expect(points[0].latitude, 40.7128);
      expect(points[1].latitude, 40.713);

      await sub.cancel();
      await controller.close();
    });

    test('filters out low accuracy positions', () async {
      final controller = StreamController<Position>();
      when(() => mockLocationService.getPositionStream(
            locationSettings: any(named: 'locationSettings'),
          ),).thenAnswer((_) => controller.stream);

      final points = <TrackingPoint>[];
      final sub = gpsService.positionStream().listen(points.add);

      // Good accuracy — should pass
      controller.add(_makePosition(accuracy: 5.0, speed: 2.0));
      // Bad accuracy — should be filtered
      controller.add(_makePosition(accuracy: 50.0, speed: 2.0));
      // Good accuracy — should pass
      controller.add(_makePosition(accuracy: 15.0, speed: 2.0));

      await Future<void>.delayed(Duration.zero);
      expect(points.length, 2);

      await sub.cancel();
      await controller.close();
    });

    test('reduces frequency when stationary', () async {
      final controller = StreamController<Position>();
      when(() => mockLocationService.getPositionStream(
            locationSettings: any(named: 'locationSettings'),
          ),).thenAnswer((_) => controller.stream);

      final points = <TrackingPoint>[];
      final sub = gpsService.positionStream().listen(points.add);

      // First stationary point — should pass (no previous stationary emit)
      controller.add(_makePosition(speed: 0.1));
      await Future<void>.delayed(Duration.zero);

      // Second stationary point immediately — should be filtered
      controller.add(_makePosition(speed: 0.2));
      await Future<void>.delayed(Duration.zero);

      // Moving point — should always pass
      controller.add(_makePosition(speed: 2.0));
      await Future<void>.delayed(Duration.zero);

      expect(points.length, 2); // first stationary + moving

      await sub.cancel();
      await controller.close();
    });
  });
}
