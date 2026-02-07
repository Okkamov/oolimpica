import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';
import 'package:oolimpica/features/activities/data/repositories/activity_repository.dart';
import 'package:oolimpica/features/activities/presentation/screens/activity_list_screen.dart';

ActivityDefinition _makeDef({
  String id = 'act-1',
  String name = '5K Run',
  String state = 'draft',
  String activityType = 'individual',
  String openness = 'open',
  String locality = 'local',
  String? description,
}) =>
    ActivityDefinition(
      id: id,
      version: 1,
      authorId: 'user-1',
      sportId: 'running',
      name: name,
      description: description,
      activityType: activityType,
      openness: openness,
      locality: locality,
      state: state,
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    );

void main() {
  Widget buildApp({
    required List<ActivityDefinition> activities,
  }) {
    return ProviderScope(
      overrides: [
        activityListProvider.overrideWith(
          (ref, filter) async => activities,
        ),
      ],
      child: const MaterialApp(
        home: ActivityListScreen(),
      ),
    );
  }

  testWidgets('renders activity cards', (tester) async {
    await tester.pumpWidget(
      buildApp(
        activities: [
          _makeDef(id: 'a1', name: 'Morning Run', state: 'draft'),
          _makeDef(
            id: 'a2',
            name: 'Group Ride',
            state: 'published',
            activityType: 'group',
          ),
        ],
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Morning Run'), findsOneWidget);
    expect(find.text('Group Ride'), findsOneWidget);
    expect(find.text('Draft'), findsOneWidget);
    expect(find.text('Published'), findsOneWidget);
  });

  testWidgets('shows empty state when no activities', (tester) async {
    await tester.pumpWidget(buildApp(activities: []));
    await tester.pumpAndSettle();

    expect(find.text('No activities found'), findsOneWidget);
    expect(
      find.text('Create your first activity to get started'),
      findsOneWidget,
    );
  });

  testWidgets('renders search bar', (tester) async {
    await tester.pumpWidget(
      buildApp(
        activities: [
          _makeDef(name: 'Alpha Run'),
          _makeDef(id: 'a2', name: 'Beta Swim'),
        ],
      ),
    );
    await tester.pumpAndSettle();

    // Search field exists
    expect(find.byType(TextField), findsOneWidget);
    expect(find.text('Search activities...'), findsOneWidget);
  });

  testWidgets('filter chips are present', (tester) async {
    await tester.pumpWidget(buildApp(activities: []));
    await tester.pumpAndSettle();

    expect(find.text('Sport'), findsOneWidget);
    expect(find.text('Type'), findsOneWidget);
    expect(find.text('State'), findsOneWidget);
  });

  testWidgets('displays activity type and openness badges', (tester) async {
    await tester.pumpWidget(
      buildApp(
        activities: [
          _makeDef(
            name: 'Hill Sprint',
            activityType: 'group',
            openness: 'closed',
            locality: 'regional',
          ),
        ],
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('group'), findsOneWidget);
    expect(find.text('closed'), findsOneWidget);
    expect(find.text('regional'), findsOneWidget);
  });
}
