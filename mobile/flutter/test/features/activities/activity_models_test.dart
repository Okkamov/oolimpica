import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';

void main() {
  group('ActivityDefinition', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 'act-1',
        'version': 1,
        'author_id': 'user-1',
        'sport_id': 'running',
        'route_id': '550e8400-e29b-41d4-a716-446655440000',
        'name': '5K Run',
        'description': 'A morning 5K run',
        'activity_type': 'individual',
        'openness': 'open',
        'locality': 'local',
        'state': 'draft',
        'created_at': '2026-01-01T00:00:00Z',
        'updated_at': '2026-01-02T00:00:00Z',
      };
      final model = ActivityDefinition.fromJson(json);
      expect(model.id, 'act-1');
      expect(model.version, 1);
      expect(model.authorId, 'user-1');
      expect(model.sportId, 'running');
      expect(model.routeId, '550e8400-e29b-41d4-a716-446655440000');
      expect(model.name, '5K Run');
      expect(model.description, 'A morning 5K run');
      expect(model.activityType, 'individual');
      expect(model.openness, 'open');
      expect(model.locality, 'local');
      expect(model.state, 'draft');

      final serialized = model.toJson();
      expect(serialized['author_id'], 'user-1');
      expect(serialized['sport_id'], 'running');
      expect(serialized['route_id'], '550e8400-e29b-41d4-a716-446655440000');
      expect(serialized['activity_type'], 'individual');
      expect(serialized['created_at'], '2026-01-01T00:00:00Z');
      expect(serialized['updated_at'], '2026-01-02T00:00:00Z');

      // Full roundtrip
      final restored = ActivityDefinition.fromJson(serialized);
      expect(restored, model);
    });

    test('handles null description', () {
      final json = {
        'id': 'act-2',
        'version': 1,
        'author_id': 'user-1',
        'sport_id': 'cycling',
        'name': 'Sprint',
        'description': null,
        'activity_type': 'group',
        'openness': 'closed',
        'locality': 'regional',
        'state': 'published',
        'created_at': '2026-01-01T00:00:00Z',
        'updated_at': '2026-01-01T00:00:00Z',
      };
      final model = ActivityDefinition.fromJson(json);
      expect(model.description, isNull);
    });
  });

  group('ActivityInstance', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 'inst-1',
        'definition_id': 'act-1',
        'state': 'pending',
        'started_at': null,
        'completed_at': null,
        'created_at': '2026-01-03T00:00:00Z',
        'updated_at': '2026-01-03T00:00:00Z',
      };
      final model = ActivityInstance.fromJson(json);
      expect(model.id, 'inst-1');
      expect(model.definitionId, 'act-1');
      expect(model.state, 'pending');
      expect(model.startedAt, isNull);
      expect(model.completedAt, isNull);

      final serialized = model.toJson();
      expect(serialized['definition_id'], 'act-1');
      final restored = ActivityInstance.fromJson(serialized);
      expect(restored, model);
    });

    test('parses with started_at and completed_at', () {
      final json = {
        'id': 'inst-2',
        'definition_id': 'act-1',
        'state': 'completed',
        'started_at': '2026-01-04T10:00:00Z',
        'completed_at': '2026-01-04T11:00:00Z',
        'created_at': '2026-01-04T09:00:00Z',
        'updated_at': '2026-01-04T11:00:00Z',
      };
      final model = ActivityInstance.fromJson(json);
      expect(model.startedAt, '2026-01-04T10:00:00Z');
      expect(model.completedAt, '2026-01-04T11:00:00Z');
    });
  });

  group('CreateActivityRequest', () {
    test('toJson produces snake_case keys', () {
      const request = CreateActivityRequest(
        name: 'Morning Run',
        sportId: 'running',
        routeId: '550e8400-e29b-41d4-a716-446655440000',
        description: 'A quick run',
        activityType: 'individual',
        openness: 'open',
        locality: 'local',
      );
      final json = request.toJson();
      expect(json['name'], 'Morning Run');
      expect(json['sport_id'], 'running');
      expect(json['route_id'], '550e8400-e29b-41d4-a716-446655440000');
      expect(json['activity_type'], 'individual');
      expect(json.containsKey('sport_id'), isTrue);
      expect(json.containsKey('activity_type'), isTrue);
    });

    test('fromJson roundtrip', () {
      final json = {
        'name': 'Test',
        'sport_id': 's1',
        'route_id': '550e8400-e29b-41d4-a716-446655440000',
        'description': null,
        'activity_type': 'group',
        'openness': 'closed',
        'locality': 'global',
      };
      final request = CreateActivityRequest.fromJson(json);
      expect(request.name, 'Test');
      expect(request.sportId, 's1');
      expect(request.routeId, '550e8400-e29b-41d4-a716-446655440000');
      expect(request.description, isNull);
      expect(CreateActivityRequest.fromJson(request.toJson()), request);
    });
  });

  group('ActivityFilter', () {
    test('default values', () {
      const filter = ActivityFilter();
      expect(filter.sportId, isNull);
      expect(filter.activityType, isNull);
      expect(filter.state, isNull);
      expect(filter.limit, 20);
      expect(filter.offset, 0);
    });

    test('fromJson and toJson roundtrip', () {
      final json = {
        'sport_id': 'running',
        'activity_type': 'individual',
        'state': 'draft',
        'limit': 10,
        'offset': 5,
      };
      final filter = ActivityFilter.fromJson(json);
      expect(filter.sportId, 'running');
      expect(filter.activityType, 'individual');
      expect(filter.state, 'draft');
      expect(filter.limit, 10);
      expect(filter.offset, 5);
      expect(ActivityFilter.fromJson(filter.toJson()), filter);
    });
  });

  group('TransitionRequest', () {
    test('toJson produces snake_case keys', () {
      const request = TransitionRequest(
        currentState: 'pending',
        targetState: 'in_progress',
      );
      final json = request.toJson();
      expect(json['current_state'], 'pending');
      expect(json['target_state'], 'in_progress');
    });

    test('fromJson roundtrip', () {
      final json = {
        'current_state': 'in_progress',
        'target_state': 'completed',
      };
      final request = TransitionRequest.fromJson(json);
      expect(request.currentState, 'in_progress');
      expect(request.targetState, 'completed');
      expect(TransitionRequest.fromJson(request.toJson()), request);
    });
  });
}
