import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';
import 'package:oolimpica/features/activities/data/repositories/activity_repository.dart';
import 'package:oolimpica/features/activities/presentation/screens/activity_detail_screen.dart';

ActivityDefinition _makeDef({
  String id = 'act-1',
  String name = '5K Run',
  String state = 'draft',
  String activityType = 'individual',
  String openness = 'open',
  String locality = 'local',
  String? description = 'A morning 5K run',
  String? routeId,
  int version = 1,
}) =>
    ActivityDefinition(
      id: id,
      version: version,
      authorId: 'user-1',
      sportId: 'running',
      routeId: routeId,
      name: name,
      description: description,
      activityType: activityType,
      openness: openness,
      locality: locality,
      state: state,
      createdAt: '2026-01-15T00:00:00Z',
      updatedAt: '2026-01-20T00:00:00Z',
    );

void main() {
  Widget buildApp({
    required ActivityDefinition activity,
  }) {
    return ProviderScope(
      overrides: [
        activityDetailProvider.overrideWith(
          (ref, id) async => activity,
        ),
      ],
      child: MaterialApp(
        home: ActivityDetailScreen(activityId: activity.id),
      ),
    );
  }

  testWidgets('renders all detail sections for draft', (tester) async {
    await tester.pumpWidget(
      buildApp(
        activity: _makeDef(
          name: 'Trail Run',
          state: 'draft',
          description: 'A scenic trail run through the mountains.',
          version: 3,
        ),
      ),
    );
    await tester.pumpAndSettle();

    // Name
    expect(find.text('Trail Run'), findsWidgets);

    // Description
    expect(find.text('Description'), findsOneWidget);
    expect(
      find.text('A scenic trail run through the mountains.'),
      findsOneWidget,
    );

    // Badges
    expect(find.text('individual'), findsOneWidget);
    expect(find.text('open'), findsOneWidget);
    expect(find.text('local'), findsOneWidget);

    // State badge
    expect(find.text('Draft'), findsOneWidget);

    // Meta
    expect(find.text('user-1'), findsOneWidget);
    expect(find.text('v3'), findsOneWidget);

    // Action: publish button for draft
    expect(find.text('Publish'), findsOneWidget);
  });

  testWidgets('renders action buttons for published', (tester) async {
    await tester.pumpWidget(
      buildApp(
        activity: _makeDef(state: 'published'),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Published'), findsOneWidget);
    expect(find.text('Create Instance'), findsOneWidget);
    expect(find.text('Deprecate'), findsOneWidget);
    // No publish button
    expect(find.text('Publish'), findsNothing);
  });

  testWidgets('no action buttons for deprecated', (tester) async {
    await tester.pumpWidget(
      buildApp(
        activity: _makeDef(state: 'deprecated'),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Deprecated'), findsOneWidget);
    expect(find.text('Publish'), findsNothing);
    expect(find.text('Create Instance'), findsNothing);
  });

  testWidgets('renders without description when null', (tester) async {
    await tester.pumpWidget(
      buildApp(
        activity: _makeDef(description: null),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Description'), findsNothing);
  });

  testWidgets('renders detail and info section', (tester) async {
    await tester.pumpWidget(
      buildApp(
        activity: _makeDef(
          activityType: 'group',
          openness: 'invite_only',
          locality: 'global',
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Details'), findsOneWidget);
    expect(find.text('Info'), findsOneWidget);
    expect(find.text('group'), findsOneWidget);
    expect(find.text('invite_only'), findsOneWidget);
    expect(find.text('global'), findsOneWidget);
  });

  testWidgets('shows route card when activity has attached route', (
    tester,
  ) async {
    await tester.pumpWidget(
      buildApp(
        activity: _makeDef(routeId: '550e8400-e29b-41d4-a716-446655440000'),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Route'), findsOneWidget);
    expect(find.text('Competition course attached'), findsOneWidget);
    expect(find.text('View Route on Map'), findsOneWidget);
  });
}
