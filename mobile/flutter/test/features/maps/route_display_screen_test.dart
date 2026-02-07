import 'package:flutter/material.dart';
import 'package:flutter_map/flutter_map.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:latlong2/latlong.dart';
import 'package:oolimpica/features/maps/data/models/map_models.dart';
import 'package:oolimpica/features/maps/presentation/screens/route_display_screen.dart';

void main() {
  group('RouteDisplayScreen', () {
    Widget buildSubject({MapRoute? route}) {
      final testRoute = route ??
          MapRoute(
            id: 'r1',
            name: 'Morning Run',
            waypoints: [
              const LatLng(40.7128, -74.0060),
              const LatLng(40.7138, -74.0050),
              const LatLng(40.7148, -74.0040),
            ],
            distanceMeters: 1234.5,
            createdAt: '2026-02-07T10:00:00Z',
          );

      return ProviderScope(
        overrides: [
          routeDetailProvider(testRoute.id)
              .overrideWith((ref) => Future.value(testRoute)),
        ],
        child: MaterialApp(
          home: RouteDisplayScreen(routeId: testRoute.id),
        ),
      );
    }

    testWidgets('renders FlutterMap when route loads', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();

      expect(find.byType(FlutterMap), findsWidgets);
    });

    testWidgets('shows route name in app bar', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();

      expect(find.text('Morning Run'), findsOneWidget);
    });

    testWidgets('shows formatted distance', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('distance_banner')), findsOneWidget);
      expect(find.text('1.23 km'), findsOneWidget);
    });

    testWidgets('shows distance in meters for short routes', (tester) async {
      await tester.pumpWidget(
        buildSubject(
          route: MapRoute(
            id: 'r2',
            name: 'Short Walk',
            waypoints: [
              const LatLng(40.7128, -74.0060),
              const LatLng(40.7129, -74.0059),
            ],
            distanceMeters: 150,
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('150 m'), findsOneWidget);
    });

    testWidgets('shows waypoint count', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();

      expect(find.text('3 points'), findsOneWidget);
    });

    testWidgets('shows zoom-to-fit button', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('zoom_fit_button')), findsOneWidget);
    });

    testWidgets('shows error state with retry button', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            routeDetailProvider('bad')
                .overrideWith((ref) => Future<MapRoute>.error('fail')),
          ],
          child: const MaterialApp(
            home: RouteDisplayScreen(routeId: 'bad'),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Failed to load route'), findsOneWidget);
      expect(find.text('Retry'), findsOneWidget);
    });
  });
}
