import 'package:flutter/material.dart';
import 'package:flutter_map/flutter_map.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:latlong2/latlong.dart';
import 'package:oolimpica/core/theme/app_colors.dart';
import 'package:oolimpica/features/maps/data/api/maps_api.dart';
import 'package:oolimpica/features/maps/data/models/map_models.dart';
import 'package:oolimpica/features/maps/presentation/widgets/oolimpica_map.dart';
import 'package:shimmer/shimmer.dart';

// ---------------------------------------------------------------------------
// Provider
// ---------------------------------------------------------------------------

final routeDetailProvider =
    FutureProvider.family<MapRoute, String>((ref, routeId) async {
  final api = ref.read(mapsApiProvider);
  return api.getRoute(routeId);
});

// ---------------------------------------------------------------------------
// Screen
// ---------------------------------------------------------------------------

class RouteDisplayScreen extends ConsumerStatefulWidget {
  const RouteDisplayScreen({super.key, required this.routeId});
  final String routeId;

  @override
  ConsumerState<RouteDisplayScreen> createState() => _RouteDisplayScreenState();
}

class _RouteDisplayScreenState extends ConsumerState<RouteDisplayScreen> {
  final _mapController = MapController();

  @override
  void dispose() {
    _mapController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final asyncRoute = ref.watch(routeDetailProvider(widget.routeId));

    return Scaffold(
      appBar: AppBar(
        leading: IconButton(
          icon: const Icon(Icons.arrow_back),
          onPressed: () => context.pop(),
        ),
        title: asyncRoute.whenOrNull(data: (r) => Text(r.name)) ??
            const Text('Route'),
        actions: [
          if (asyncRoute.hasValue)
            IconButton(
              key: const Key('zoom_fit_button'),
              icon: const Icon(Icons.fit_screen),
              tooltip: 'Zoom to fit',
              onPressed: () => _zoomToFit(asyncRoute.value!),
            ),
        ],
      ),
      body: asyncRoute.when(
        loading: () => const _MapShimmer(),
        error: (e, _) => Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(
                Icons.error_outline,
                size: 48,
                color: Theme.of(context).colorScheme.error,
              ),
              const SizedBox(height: 12),
              Text(
                'Failed to load route',
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 8),
              FilledButton.tonal(
                onPressed: () =>
                    ref.invalidate(routeDetailProvider(widget.routeId)),
                child: const Text('Retry'),
              ),
            ],
          ),
        ),
        data: (route) => _RouteMapBody(
          route: route,
          mapController: _mapController,
        ),
      ),
    );
  }

  void _zoomToFit(MapRoute route) {
    if (route.waypoints.isEmpty) return;
    final bounds = LatLngBounds.fromPoints(route.waypoints);
    _mapController.fitCamera(
      CameraFit.bounds(
        bounds: bounds,
        padding: const EdgeInsets.all(48),
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// Body
// ---------------------------------------------------------------------------

class _RouteMapBody extends StatelessWidget {
  const _RouteMapBody({required this.route, required this.mapController});
  final MapRoute route;
  final MapController mapController;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final center = route.waypoints.isNotEmpty
        ? route.waypoints[route.waypoints.length ~/ 2]
        : const LatLng(0, 0);

    return Stack(
      children: [
        OolimpicaMap(
          key: const Key('route_display_map'),
          center: center,
          zoom: 14,
          routePoints: route.waypoints,
          mapController: mapController,
          showZoomControls: false,
          extraMarkers: _buildStartFinishMarkers(),
        ),

        // Distance banner
        Positioned(
          bottom: 0,
          left: 0,
          right: 0,
          child: Container(
            key: const Key('distance_banner'),
            padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 14),
            decoration: BoxDecoration(
              color: theme.colorScheme.surface,
              boxShadow: [
                BoxShadow(
                  color: Colors.black.withValues(alpha: 0.1),
                  blurRadius: 8,
                  offset: const Offset(0, -2),
                ),
              ],
            ),
            child: Row(
              children: [
                const Icon(Icons.straighten, color: AppColors.primary),
                const SizedBox(width: 8),
                Text(
                  _formatDistance(route.distanceMeters),
                  key: const Key('distance_text'),
                  style: theme.textTheme.titleMedium
                      ?.copyWith(fontWeight: FontWeight.bold),
                ),
                const Spacer(),
                Text(
                  '${route.waypoints.length} points',
                  style: theme.textTheme.bodySmall
                      ?.copyWith(color: AppColors.textSecondaryLight),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }

  List<Marker> _buildStartFinishMarkers() {
    if (route.waypoints.isEmpty) return [];
    return [
      Marker(
        point: route.waypoints.first,
        width: 32,
        height: 32,
        child: const Icon(
          Icons.flag,
          key: Key('start_pin'),
          color: AppColors.success,
          size: 32,
        ),
      ),
      if (route.waypoints.length > 1)
        Marker(
          point: route.waypoints.last,
          width: 32,
          height: 32,
          child: const Icon(
            Icons.flag,
            key: Key('finish_pin'),
            color: AppColors.error,
            size: 32,
          ),
        ),
    ];
  }

  String _formatDistance(double meters) {
    if (meters >= 1000) {
      return '${(meters / 1000).toStringAsFixed(2)} km';
    }
    return '${meters.toStringAsFixed(0)} m';
  }
}

// ---------------------------------------------------------------------------
// Shimmer
// ---------------------------------------------------------------------------

class _MapShimmer extends StatelessWidget {
  const _MapShimmer();

  @override
  Widget build(BuildContext context) {
    return Shimmer.fromColors(
      baseColor: Colors.grey.shade300,
      highlightColor: Colors.grey.shade100,
      child: Container(
        width: double.infinity,
        height: double.infinity,
        color: Colors.white,
      ),
    );
  }
}
