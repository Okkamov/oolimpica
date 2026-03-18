import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/activities/data/api/activity_api.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';

class MockDio extends Mock implements Dio {}

Map<String, dynamic> _sampleDefinitionJson({
  String id = 'act-1',
  String? routeId,
}) => {
      'id': id,
      'version': 1,
      'author_id': 'user-1',
      'sport_id': 'running',
      'route_id': routeId,
      'name': '5K Run',
      'description': 'Morning run',
      'activity_type': 'individual',
      'openness': 'open',
      'locality': 'local',
      'state': 'draft',
      'created_at': '2026-01-01T00:00:00Z',
      'updated_at': '2026-01-01T00:00:00Z',
    };

Map<String, dynamic> _sampleInstanceJson() => {
      'id': 'inst-1',
      'definition_id': 'act-1',
      'state': 'pending',
      'started_at': null,
      'completed_at': null,
      'created_at': '2026-01-01T00:00:00Z',
      'updated_at': '2026-01-01T00:00:00Z',
    };

void main() {
  late MockDio mockDio;
  late ActivityApi api;

  setUp(() {
    mockDio = MockDio();
    api = ActivityApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  group('listActivities', () {
    test('returns list on success', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/activities',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [_sampleDefinitionJson(), _sampleDefinitionJson(id: 'act-2')],
          statusCode: 200,
          requestOptions: RequestOptions(path: '/activities'),
        ),
      );

      final result = await api.listActivities(
        const ActivityFilter(limit: 20, offset: 0),
      );
      expect(result, hasLength(2));
      expect(result[0].id, 'act-1');
      expect(result[1].id, 'act-2');
    });

    test('throws ApiException on error', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/activities',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Forbidden'},
            statusCode: 403,
            requestOptions: RequestOptions(path: '/activities'),
          ),
          requestOptions: RequestOptions(path: '/activities'),
        ),
      );

      expect(
        () => api.listActivities(const ActivityFilter()),
        throwsA(isA<ApiException>()),
      );
    });
  });

  group('getActivity', () {
    test('returns activity on success', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/activities/act-1'),
      ).thenAnswer(
        (_) async => Response(
          data: _sampleDefinitionJson(),
          statusCode: 200,
          requestOptions: RequestOptions(path: '/activities/act-1'),
        ),
      );

      final result = await api.getActivity('act-1');
      expect(result.id, 'act-1');
      expect(result.name, '5K Run');
    });

    test('parses attached route id', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/activities/act-1'),
      ).thenAnswer(
        (_) async => Response(
          data: _sampleDefinitionJson(
            routeId: '550e8400-e29b-41d4-a716-446655440000',
          ),
          statusCode: 200,
          requestOptions: RequestOptions(path: '/activities/act-1'),
        ),
      );

      final result = await api.getActivity('act-1');
      expect(result.routeId, '550e8400-e29b-41d4-a716-446655440000');
    });

    test('throws ApiException on 404', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/activities/bad'),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Not found'},
            statusCode: 404,
            requestOptions: RequestOptions(path: '/activities/bad'),
          ),
          requestOptions: RequestOptions(path: '/activities/bad'),
        ),
      );

      expect(
        () => api.getActivity('bad'),
        throwsA(isA<ApiException>()),
      );
    });
  });

  group('createActivity', () {
    test('returns created definition', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/activities',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: _sampleDefinitionJson(),
          statusCode: 201,
          requestOptions: RequestOptions(path: '/activities'),
        ),
      );

      final result = await api.createActivity(
        const CreateActivityRequest(
          name: '5K Run',
          sportId: 'running',
          activityType: 'individual',
          openness: 'open',
          locality: 'local',
        ),
      );
      expect(result.id, 'act-1');
    });
  });

  group('publishActivity', () {
    test('returns updated definition', () async {
      final published = _sampleDefinitionJson()..['state'] = 'published';
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/activities/act-1/publish',
        ),
      ).thenAnswer(
        (_) async => Response(
          data: published,
          statusCode: 200,
          requestOptions: RequestOptions(
            path: '/activities/act-1/publish',
          ),
        ),
      );

      final result = await api.publishActivity('act-1');
      expect(result.state, 'published');
    });
  });

  group('deprecateActivity', () {
    test('returns deprecated definition', () async {
      final deprecated = _sampleDefinitionJson()..['state'] = 'deprecated';
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/activities/act-1/deprecate',
        ),
      ).thenAnswer(
        (_) async => Response(
          data: deprecated,
          statusCode: 200,
          requestOptions: RequestOptions(
            path: '/activities/act-1/deprecate',
          ),
        ),
      );

      final result = await api.deprecateActivity('act-1');
      expect(result.state, 'deprecated');
    });
  });

  group('createInstance', () {
    test('returns instance on success', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/activities/act-1/instances',
        ),
      ).thenAnswer(
        (_) async => Response(
          data: _sampleInstanceJson(),
          statusCode: 201,
          requestOptions: RequestOptions(
            path: '/activities/act-1/instances',
          ),
        ),
      );

      final result = await api.createInstance('act-1');
      expect(result.id, 'inst-1');
      expect(result.definitionId, 'act-1');
    });
  });

  group('transitionInstance', () {
    test('returns transitioned instance', () async {
      final transitioned = _sampleInstanceJson()..['state'] = 'in_progress';
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/activities/act-1/instances/inst-1/transition',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: transitioned,
          statusCode: 200,
          requestOptions: RequestOptions(
            path: '/activities/act-1/instances/inst-1/transition',
          ),
        ),
      );

      final result = await api.transitionInstance(
        activityId: 'act-1',
        instanceId: 'inst-1',
        request: const TransitionRequest(
          currentState: 'pending',
          targetState: 'in_progress',
        ),
      );
      expect(result.state, 'in_progress');
    });
  });
}
