import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/tracking/data/api/tracking_api.dart';
import 'package:oolimpica/features/tracking/data/models/tracking_models.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late TrackingApi api;

  setUp(() {
    mockDio = MockDio();
    api = TrackingApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  group('TrackingApi', () {
    test('startSession returns TrackingSession', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/tracking/sessions',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 's1',
            'activity_instance_id': 'ai1',
            'state': 'active',
            'point_count': 0,
            'distance': 0.0,
            'duration': 0,
          },
          statusCode: 201,
          requestOptions: RequestOptions(path: '/tracking/sessions'),
        ),
      );

      final session = await api.startSession(
        const CreateSessionRequest(activityInstanceId: 'ai1'),
      );
      expect(session.id, 's1');
      expect(session.state, SessionState.active);
    });

    test('getSession returns TrackingSession', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>(
          '/tracking/sessions/s1',
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 's1',
            'activity_instance_id': 'ai1',
            'state': 'active',
            'point_count': 10,
            'distance': 500.0,
            'duration': 120,
          },
          statusCode: 200,
          requestOptions: RequestOptions(path: '/tracking/sessions/s1'),
        ),
      );

      final session = await api.getSession('s1');
      expect(session.id, 's1');
      expect(session.pointCount, 10);
      expect(session.distance, 500.0);
    });

    test('batchPoints sends points successfully', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/tracking/sessions/s1/points',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {'status': 'ok'},
          statusCode: 200,
          requestOptions:
              RequestOptions(path: '/tracking/sessions/s1/points'),
        ),
      );

      await api.batchPoints(
        's1',
        BatchPointsRequest(
          points: [
            TrackingPoint(
              timestamp: DateTime.utc(2026, 2, 7),
              latitude: 40.0,
              longitude: -74.0,
            ),
          ],
        ),
      );

      verify(
        () => mockDio.post<Map<String, dynamic>>(
          '/tracking/sessions/s1/points',
          data: any(named: 'data'),
        ),
      ).called(1);
    });

    test('completeSession returns completed session', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/tracking/sessions/s1/complete',
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 's1',
            'activity_instance_id': 'ai1',
            'state': 'completed',
            'point_count': 100,
            'distance': 5000.0,
            'duration': 1800,
          },
          statusCode: 200,
          requestOptions:
              RequestOptions(path: '/tracking/sessions/s1/complete'),
        ),
      );

      final session = await api.completeSession('s1');
      expect(session.state, SessionState.completed);
      expect(session.pointCount, 100);
    });

    test('startSession throws ApiException on error', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/tracking/sessions',
          data: any(named: 'data'),
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Bad request'},
            statusCode: 400,
            requestOptions: RequestOptions(path: '/tracking/sessions'),
          ),
          requestOptions: RequestOptions(path: '/tracking/sessions'),
        ),
      );

      expect(
        () => api.startSession(
          const CreateSessionRequest(activityInstanceId: 'ai1'),
        ),
        throwsA(isA<ApiException>()),
      );
    });

    test('getSession throws ApiException on 404', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>(
          '/tracking/sessions/unknown',
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Not found'},
            statusCode: 404,
            requestOptions:
                RequestOptions(path: '/tracking/sessions/unknown'),
          ),
          requestOptions:
              RequestOptions(path: '/tracking/sessions/unknown'),
        ),
      );

      expect(
        () => api.getSession('unknown'),
        throwsA(isA<ApiException>()),
      );
    });
  });
}
