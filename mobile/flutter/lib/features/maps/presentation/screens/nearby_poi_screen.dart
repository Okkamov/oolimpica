import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:latlong2/latlong.dart';
import 'package:oolimpica/core/theme/app_colors.dart';
import 'package:oolimpica/features/maps/data/api/maps_api.dart';
import 'package:oolimpica/features/maps/data/models/map_models.dart';
import 'package:oolimpica/features/maps/presentation/widgets/oolimpica_map.dart';

// ---------------------------------------------------------------------------
// Provider
// ---------------------------------------------------------------------------

final _nearbyPoisParamsProvider =
    StateProvider<({double lat, double lng, double radius})>(
  (ref) => (lat: 40.7128, lng: -74.0060, radius: 1000),
);

final nearbyPoisProvider =
    FutureProvider<List<PointOfInterest>>((ref) async {
  final params = ref.watch(_nearbyPoisParamsProvider);
  final api = ref.read(mapsApiProvider);
  return api.nearbyPois(
    latitude: params.lat,
    longitude: params.lng,
    radiusMeters: params.radius,
  );
});

// ---------------------------------------------------------------------------
// Screen
// ---------------------------------------------------------------------------

class NearbyPoiScreen extends ConsumerWidget {
  const NearbyPoiScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final asyncPois = ref.watch(nearbyPoisProvider);
    final params = ref.watch(_nearbyPoisParamsProvider);

    return Scaffold(
      appBar: AppBar(
        leading: IconButton(
          icon: const Icon(Icons.arrow_back),
          onPressed: () => context.pop(),
        ),
        title: const Text('Nearby Places'),
      ),
      body: Column(
        children: [
          // Map
          Expanded(
            flex: 3,
            child: OolimpicaMap(
              key: const Key('nearby_poi_map'),
              center: LatLng(params.lat, params.lng),
              zoom: 15,
              pois: asyncPois.valueOrNull,
              userPosition: LatLng(params.lat, params.lng),
            ),
          ),

          // Bottom sheet list
          Expanded(
            flex: 2,
            child: Container(
              key: const Key('poi_bottom_sheet'),
              decoration: BoxDecoration(
                color: Theme.of(context).colorScheme.surface,
                borderRadius:
                    const BorderRadius.vertical(top: Radius.circular(16)),
                boxShadow: [
                  BoxShadow(
                    color: Colors.black.withValues(alpha: 0.08),
                    blurRadius: 8,
                    offset: const Offset(0, -2),
                  ),
                ],
              ),
              child: asyncPois.when(
                loading: () =>
                    const Center(child: CircularProgressIndicator()),
                error: (e, _) => Center(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      const Icon(Icons.error_outline, size: 32),
                      const SizedBox(height: 8),
                      const Text('Failed to load nearby places'),
                      const SizedBox(height: 8),
                      FilledButton.tonal(
                        onPressed: () => ref.invalidate(nearbyPoisProvider),
                        child: const Text('Retry'),
                      ),
                    ],
                  ),
                ),
                data: (pois) => pois.isEmpty
                    ? const Center(
                        child: Text(
                          'No places found nearby',
                          key: Key('empty_pois_text'),
                        ),
                      )
                    : ListView.separated(
                        key: const Key('poi_list'),
                        padding: const EdgeInsets.symmetric(
                          horizontal: 16,
                          vertical: 12,
                        ),
                        itemCount: pois.length,
                        separatorBuilder: (_, __) => const Divider(height: 1),
                        itemBuilder: (context, index) =>
                            _PoiListTile(poi: pois[index]),
                      ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// POI tile
// ---------------------------------------------------------------------------

class _PoiListTile extends StatelessWidget {
  const _PoiListTile({required this.poi});
  final PointOfInterest poi;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ListTile(
      leading: CircleAvatar(
        backgroundColor: AppColors.secondary.withValues(alpha: 0.12),
        child: Icon(_iconForType(poi.type), color: AppColors.secondary),
      ),
      title: Text(
        poi.name,
        style: theme.textTheme.bodyLarge
            ?.copyWith(fontWeight: FontWeight.w600),
      ),
      subtitle: Text(
        poi.type[0].toUpperCase() + poi.type.substring(1),
        style: theme.textTheme.bodySmall
            ?.copyWith(color: AppColors.textSecondaryLight),
      ),
      trailing: const Icon(
        Icons.chevron_right,
        color: AppColors.textSecondaryLight,
      ),
    );
  }

  static IconData _iconForType(String type) {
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
