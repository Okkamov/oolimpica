import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/features/tracking/data/api/tracking_api.dart';
import 'package:oolimpica/features/tracking/data/repositories/gps_service.dart';
import 'package:oolimpica/features/tracking/data/repositories/tracking_repository.dart';
import 'package:oolimpica/features/tracking/presentation/screens/tracking_session_screen.dart';

class MockTrackingApi extends Mock implements TrackingApi {}

class MockGpsService extends Mock implements GpsService {}

void main() {
  group('TrackingSessionScreen', () {
    Widget buildSubject({TrackingState? initialState}) {
      final mockApi = MockTrackingApi();
      final mockGps = MockGpsService();
      final repo = TrackingRepository(api: mockApi, gpsService: mockGps);

      return ProviderScope(
        overrides: [
          trackingStateProvider.overrideWith(
            (ref) {
              final notifier = _FakeTrackingNotifier(
                repo,
                initialState ?? const TrackingState(
                  status: TrackingStatus.active,
                  stats: TrackingStats(
                    distance: 1234.5,
                    duration: Duration(minutes: 12, seconds: 34),
                    currentSpeed: 3.5,
                    avgSpeed: 2.8,
                    maxSpeed: 5.0,
                    pointCount: 50,
                  ),
                ),
              );
              return notifier;
            },
          ),
        ],
        child: const MaterialApp(
          home: TrackingSessionScreen(activityInstanceId: 'test-ai'),
        ),
      );
    }

    testWidgets('renders duration text', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pump();

      expect(find.byKey(const Key('duration_text')), findsOneWidget);
      expect(find.text('00:12:34'), findsOneWidget);
    });

    testWidgets('renders distance tile', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pump();

      expect(find.byKey(const Key('distance_tile')), findsOneWidget);
      expect(find.text('1.23'), findsOneWidget); // 1234.5m -> 1.23 km
    });

    testWidgets('renders speed tile', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pump();

      expect(find.byKey(const Key('speed_tile')), findsOneWidget);
      // 3.5 m/s * 3.6 = 12.6 km/h
      expect(find.text('12.6'), findsOneWidget);
    });

    testWidgets('shows pause and stop buttons when active', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pump();

      expect(find.byKey(const Key('pause_button')), findsOneWidget);
      expect(find.byKey(const Key('stop_button')), findsOneWidget);
      expect(find.byKey(const Key('resume_button')), findsNothing);
    });

    testWidgets('shows resume and stop buttons when paused', (tester) async {
      await tester.pumpWidget(buildSubject(
        initialState: const TrackingState(
          status: TrackingStatus.paused,
          stats: TrackingStats(
            distance: 500,
            duration: Duration(minutes: 5),
            currentSpeed: 0,
            avgSpeed: 1.5,
            maxSpeed: 3.0,
            pointCount: 20,
          ),
        ),
      ),);
      await tester.pump();

      expect(find.byKey(const Key('resume_button')), findsOneWidget);
      expect(find.byKey(const Key('stop_button')), findsOneWidget);
      expect(find.byKey(const Key('pause_button')), findsNothing);
    });

    testWidgets('shows start button when idle', (tester) async {
      await tester.pumpWidget(buildSubject(
        initialState: const TrackingState(),
      ),);
      await tester.pump();

      expect(find.byKey(const Key('start_button')), findsOneWidget);
      expect(find.byKey(const Key('pause_button')), findsNothing);
      expect(find.byKey(const Key('stop_button')), findsNothing);
    });
  });
}

/// A fake notifier that sets initial state and no-ops on session actions.
class _FakeTrackingNotifier extends TrackingNotifier {
  _FakeTrackingNotifier(super.repository, TrackingState initialState) {
    state = initialState;
  }

  @override
  Future<void> startSession(String activityInstanceId) async {
    // no-op in widget tests
  }
}
