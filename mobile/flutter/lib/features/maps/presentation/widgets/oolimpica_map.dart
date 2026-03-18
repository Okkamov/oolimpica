import 'package:flutter/material.dart';
import 'package:flutter_map/flutter_map.dart';
import 'package:latlong2/latlong.dart';
import 'package:oolimpica/core/theme/app_colors.dart';
import 'package:oolimpica/features/maps/data/models/map_models.dart';

/// Reusable map widget backed by [FlutterMap] with OpenStreetMap tiles.
class OolimpicaMap extends StatelessWidget {
  const OolimpicaMap({
    super.key,
    this.center,
    this.zoom = 13.0,
    this.routePoints,
    this.routeColor = AppColors.primary,
    this.highlightedRoutePoints,
    this.highlightedRouteColor = AppColors.secondary,
    this.pois,
    this.userPosition,
    this.showZoomControls = true,
    this.onTap,
    this.mapController,
    this.extraMarkers,
  });

  /// Initial center of the map. Defaults to (0, 0) if not provided.
  final LatLng? center;

  /// Initial zoom level.
  final double zoom;

  /// Optional polyline to draw for a route.
  final List<LatLng>? routePoints;

  /// Color for the main route polyline.
  final Color routeColor;

  /// Optional highlighted subsection drawn above the main route.
  final List<LatLng>? highlightedRoutePoints;

  /// Color for the highlighted route subsection.
  final Color highlightedRouteColor;

  /// Optional POI markers.
  final List<PointOfInterest>? pois;

  /// Optional user position shown as a blue dot.
  final LatLng? userPosition;

  /// Whether to show zoom +/– controls.
  final bool showZoomControls;

  /// Tap callback (latitude, longitude).
  final void Function(LatLng)? onTap;

  /// External map controller.
  final MapController? mapController;

  /// Additional custom markers (e.g. start/finish pins).
  final List<Marker>? extraMarkers;

  @override
  Widget build(BuildContext context) {
    return FlutterMap(
      key: const Key('oolimpica_flutter_map'),
      mapController: mapController,
      options: MapOptions(
        initialCenter: center ?? const LatLng(0, 0),
        initialZoom: zoom,
        onTap: onTap != null ? (_, latLng) => onTap!(latLng) : null,
      ),
      children: [
        // OSM tile layer
        TileLayer(
          key: const Key('osm_tile_layer'),
          urlTemplate: 'https://tile.openstreetmap.org/{z}/{x}/{y}.png',
          userAgentPackageName: 'com.oolimpica.app',
        ),

        // Route polyline
        if (routePoints != null && routePoints!.isNotEmpty)
          PolylineLayer(
            key: const Key('route_polyline_layer'),
            polylines: [
              Polyline(
                points: routePoints!,
                strokeWidth: 4.0,
                color: routeColor,
              ),
            ],
          ),

        if (highlightedRoutePoints != null && highlightedRoutePoints!.isNotEmpty)
          PolylineLayer(
            polylines: [
              Polyline(
                points: highlightedRoutePoints!,
                strokeWidth: 6.0,
                color: highlightedRouteColor,
              ),
            ],
          ),

        // POI markers
        if (pois != null && pois!.isNotEmpty)
          MarkerLayer(
            key: const Key('poi_marker_layer'),
            markers: pois!.map(_buildPoiMarker).toList(),
          ),

        // Extra custom markers
        if (extraMarkers != null && extraMarkers!.isNotEmpty)
          MarkerLayer(
            key: const Key('extra_marker_layer'),
            markers: extraMarkers!,
          ),

        // User position blue dot
        if (userPosition != null)
          MarkerLayer(
            key: const Key('user_position_layer'),
            markers: [
              Marker(
                point: userPosition!,
                width: 20,
                height: 20,
                child: Container(
                  decoration: BoxDecoration(
                    color: AppColors.info,
                    shape: BoxShape.circle,
                    border: Border.all(color: Colors.white, width: 2),
                    boxShadow: const [
                      BoxShadow(
                        color: Colors.black26,
                        blurRadius: 4,
                        offset: Offset(0, 2),
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ),

        // Zoom controls
        if (showZoomControls)
          Align(
            alignment: Alignment.bottomRight,
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  _ZoomButton(
                    key: const Key('zoom_in_button'),
                    icon: Icons.add,
                    onPressed: () => mapController?.move(
                      mapController!.camera.center,
                      mapController!.camera.zoom + 1,
                    ),
                  ),
                  const SizedBox(height: 8),
                  _ZoomButton(
                    key: const Key('zoom_out_button'),
                    icon: Icons.remove,
                    onPressed: () => mapController?.move(
                      mapController!.camera.center,
                      mapController!.camera.zoom - 1,
                    ),
                  ),
                ],
              ),
            ),
          ),
      ],
    );
  }

  Marker _buildPoiMarker(PointOfInterest poi) {
    return Marker(
      point: LatLng(poi.latitude, poi.longitude),
      width: 36,
      height: 36,
      child: Tooltip(
        message: poi.name,
        child: Icon(
          _poiIcon(poi.type),
          color: AppColors.secondary,
          size: 36,
        ),
      ),
    );
  }

  static IconData _poiIcon(String type) {
    return switch (type.toLowerCase()) {
      'restaurant' || 'food' => Icons.restaurant,
      'park' || 'nature' => Icons.park,
      'hospital' || 'medical' => Icons.local_hospital,
      'sports' || 'gym' => Icons.sports,
      'water' || 'fountain' => Icons.water_drop,
      'parking' => Icons.local_parking,
      'toilet' || 'restroom' => Icons.wc,
      _ => Icons.place,
    };
  }
}

class _ZoomButton extends StatelessWidget {
  const _ZoomButton({
    super.key,
    required this.icon,
    required this.onPressed,
  });

  final IconData icon;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    return Material(
      elevation: 2,
      shape: const CircleBorder(),
      color: Theme.of(context).colorScheme.surface,
      child: InkWell(
        onTap: onPressed,
        customBorder: const CircleBorder(),
        child: Padding(
          padding: const EdgeInsets.all(8),
          child: Icon(icon, size: 20),
        ),
      ),
    );
  }
}
