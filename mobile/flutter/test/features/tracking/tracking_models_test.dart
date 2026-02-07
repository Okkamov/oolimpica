import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/tracking/data/models/tracking_models.dart';

void main() {
  group('TrackingSession', () {
    test('toJson and fromJson roundtrip', () {
      const session = TrackingSession(
        id: 's1',
        activityInstanceId: 'ai1',
        state: SessionState.active,
        pointCount: 42,
        distance: 1234.5,
        duration: 600,
        createdAt: '2026-02-07T10:00:00Z',
        updatedAt: '2026-02-07T10:10:00Z',
      );
      final json = session.toJson();
      final restored = TrackingSession.fromJson(json);
      expect(restored.id, 's1');
      expect(restored.activityInstanceId, 'ai1');
      expect(restored.state, SessionState.active);
      expect(restored.pointCount, 42);
      expect(restored.distance, 1234.5);
      expect(restored.duration, 600);
      expect(restored.createdAt, '2026-02-07T10:00:00Z');
    });

    test('fromJson parses snake_case keys', () {
      final json = {
        'id': 's2',
        'activity_instance_id': 'ai2',
        'state': 'completed',
        'point_count': 100,
        'distance': 5000.0,
        'duration': 1800,
      };
      final session = TrackingSession.fromJson(json);
      expect(session.activityInstanceId, 'ai2');
      expect(session.state, SessionState.completed);
      expect(session.pointCount, 100);
    });

    test('defaults for optional fields', () {
      final json = {
        'id': 's3',
        'activity_instance_id': 'ai3',
        'state': 'active',
      };
      final session = TrackingSession.fromJson(json);
      expect(session.pointCount, 0);
      expect(session.distance, 0.0);
      expect(session.duration, 0);
      expect(session.createdAt, isNull);
    });
  });

  group('TrackingPoint', () {
    test('toJson and fromJson roundtrip', () {
      final point = TrackingPoint(
        timestamp: DateTime.utc(2026, 2, 7, 10, 0, 0),
        latitude: 40.7128,
        longitude: -74.0060,
        altitude: 10.0,
        speed: 3.5,
        heading: 180.0,
        accuracy: 5.0,
        heartRate: 150,
        cadence: 90,
        power: 200,
      );
      final json = point.toJson();
      final restored = TrackingPoint.fromJson(json);
      expect(restored.latitude, 40.7128);
      expect(restored.longitude, -74.0060);
      expect(restored.altitude, 10.0);
      expect(restored.speed, 3.5);
      expect(restored.heartRate, 150);
      expect(restored.cadence, 90);
      expect(restored.power, 200);
    });

    test('fromJson handles null optional fields', () {
      final json = {
        'timestamp': '2026-02-07T10:00:00.000Z',
        'latitude': 51.5,
        'longitude': -0.12,
      };
      final point = TrackingPoint.fromJson(json);
      expect(point.latitude, 51.5);
      expect(point.altitude, isNull);
      expect(point.speed, isNull);
      expect(point.heartRate, isNull);
    });
  });

  group('CreateSessionRequest', () {
    test('toJson and fromJson roundtrip', () {
      const request = CreateSessionRequest(activityInstanceId: 'ai1');
      final json = request.toJson();
      expect(json['activity_instance_id'], 'ai1');
      final restored = CreateSessionRequest.fromJson(json);
      expect(restored.activityInstanceId, 'ai1');
    });
  });

  group('BatchPointsRequest', () {
    test('toJson and fromJson roundtrip', () {
      final request = BatchPointsRequest(
        points: [
          TrackingPoint(
            timestamp: DateTime.utc(2026, 2, 7, 10, 0, 0),
            latitude: 40.0,
            longitude: -74.0,
          ),
          TrackingPoint(
            timestamp: DateTime.utc(2026, 2, 7, 10, 0, 1),
            latitude: 40.001,
            longitude: -74.001,
          ),
        ],
      );
      final json = request.toJson();
      expect((json['points'] as List).length, 2);
      final restored = BatchPointsRequest.fromJson(json);
      expect(restored.points.length, 2);
      expect(restored.points.first.latitude, 40.0);
    });
  });
}
