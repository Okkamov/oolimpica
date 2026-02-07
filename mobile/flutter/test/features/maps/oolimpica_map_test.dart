import 'package:flutter/material.dart';
import 'package:flutter_map/flutter_map.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:latlong2/latlong.dart';
import 'package:oolimpica/features/maps/data/models/map_models.dart';
import 'package:oolimpica/features/maps/presentation/widgets/oolimpica_map.dart';

void main() {
  group('OolimpicaMap', () {
    testWidgets('renders FlutterMap widget', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: OolimpicaMap(
              center: LatLng(40.7128, -74.0060),
              zoom: 13,
            ),
          ),
        ),
      );

      expect(find.byType(FlutterMap), findsOneWidget);
      expect(find.byKey(const Key('oolimpica_flutter_map')), findsOneWidget);
    });

    testWidgets('renders OSM tile layer', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: OolimpicaMap(),
          ),
        ),
      );

      expect(find.byType(TileLayer), findsOneWidget);
    });

    testWidgets('renders route polyline when routePoints provided',
        (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: OolimpicaMap(
              center: LatLng(40.7128, -74.0060),
              routePoints: [
                LatLng(40.7128, -74.0060),
                LatLng(40.7138, -74.0050),
              ],
            ),
          ),
        ),
      );

      expect(find.byKey(const Key('route_polyline_layer')), findsOneWidget);
    });

    testWidgets('does not render polyline when routePoints is null',
        (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: OolimpicaMap(
              center: LatLng(40.7128, -74.0060),
            ),
          ),
        ),
      );

      expect(find.byKey(const Key('route_polyline_layer')), findsNothing);
    });

    testWidgets('renders POI markers when pois provided', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: OolimpicaMap(
              center: LatLng(40.7128, -74.0060),
              pois: [
                PointOfInterest(
                  id: 'p1',
                  name: 'Park',
                  type: 'park',
                  latitude: 40.7128,
                  longitude: -74.0060,
                ),
              ],
            ),
          ),
        ),
      );

      expect(find.byKey(const Key('poi_marker_layer')), findsOneWidget);
    });

    testWidgets('renders user position when provided', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: OolimpicaMap(
              center: LatLng(40.7128, -74.0060),
              userPosition: LatLng(40.7128, -74.0060),
            ),
          ),
        ),
      );

      expect(find.byKey(const Key('user_position_layer')), findsOneWidget);
    });

    testWidgets('hides zoom controls when showZoomControls is false',
        (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: OolimpicaMap(
              showZoomControls: false,
            ),
          ),
        ),
      );

      expect(find.byKey(const Key('zoom_in_button')), findsNothing);
      expect(find.byKey(const Key('zoom_out_button')), findsNothing);
    });
  });
}
