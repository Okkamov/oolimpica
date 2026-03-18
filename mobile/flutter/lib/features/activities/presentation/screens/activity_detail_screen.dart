import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:intl/intl.dart';
import 'package:oolimpica/core/theme/app_colors.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';
import 'package:oolimpica/features/activities/data/repositories/activity_repository.dart';
import 'package:oolimpica/features/maps/presentation/screens/route_display_screen.dart';
import 'package:shimmer/shimmer.dart';

class ActivityDetailScreen extends ConsumerWidget {
  const ActivityDetailScreen({super.key, required this.activityId});
  final String activityId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final asyncActivity = ref.watch(activityDetailProvider(activityId));
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(
        leading: IconButton(
          icon: const Icon(Icons.arrow_back),
          onPressed: () => context.go('/activities'),
        ),
        title: asyncActivity.whenOrNull(
              data: (a) => Text(a.name),
            ) ??
            const Text('Activity'),
      ),
      body: asyncActivity.when(
        loading: () => const _DetailShimmer(),
        error: (e, _) => Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(
                Icons.error_outline,
                size: 48,
                color: theme.colorScheme.error,
              ),
              const SizedBox(height: 12),
              Text(
                'Failed to load activity',
                style: theme.textTheme.titleMedium,
              ),
              const SizedBox(height: 8),
              FilledButton.tonal(
                onPressed: () =>
                    ref.invalidate(activityDetailProvider(activityId)),
                child: const Text('Retry'),
              ),
            ],
          ),
        ),
        data: (activity) => _ActivityDetailBody(activity: activity),
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// Body
// ---------------------------------------------------------------------------

class _ActivityDetailBody extends ConsumerWidget {
  const _ActivityDetailBody({required this.activity});
  final ActivityDefinition activity;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final dateFormat = DateFormat.yMMMd();

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Header
          Row(
            children: [
              Expanded(
                child: Text(
                  activity.name,
                  style: theme.textTheme.headlineSmall
                      ?.copyWith(fontWeight: FontWeight.bold),
                ),
              ),
              _StateBadge(state: activity.state),
            ],
          ),
          const SizedBox(height: 16),

          // Description
          if (activity.description != null &&
              activity.description!.isNotEmpty) ...[
            Text(
              'Description',
              style: theme.textTheme.titleSmall
                  ?.copyWith(fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 4),
            Text(
              activity.description!,
              style: theme.textTheme.bodyMedium,
            ),
            const SizedBox(height: 20),
          ],

          // Badges
          Text(
            'Details',
            style: theme.textTheme.titleSmall
                ?.copyWith(fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              _InfoBadge(
                icon: Icons.category_outlined,
                label: 'Type',
                value: activity.activityType,
              ),
              _InfoBadge(
                icon: Icons.lock_open_outlined,
                label: 'Openness',
                value: activity.openness,
              ),
              _InfoBadge(
                icon: Icons.place_outlined,
                label: 'Locality',
                value: activity.locality,
              ),
            ],
          ),
          const SizedBox(height: 20),

          // Meta info
          Text(
            'Info',
            style: theme.textTheme.titleSmall
                ?.copyWith(fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 8),
          _MetaRow(
            icon: Icons.person_outline,
            label: 'Author',
            value: activity.authorId,
          ),
          _MetaRow(
            icon: Icons.tag,
            label: 'Version',
            value: 'v${activity.version}',
          ),
          _MetaRow(
            icon: Icons.calendar_today_outlined,
            label: 'Created',
            value: _tryFormatDate(activity.createdAt, dateFormat),
          ),
          _MetaRow(
            icon: Icons.update_outlined,
            label: 'Updated',
            value: _tryFormatDate(activity.updatedAt, dateFormat),
          ),
          if (activity.routeId != null && activity.routeId!.isNotEmpty) ...[
            const SizedBox(height: 20),
            Text(
              'Route',
              style: theme.textTheme.titleSmall
                  ?.copyWith(fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 8),
            _RouteCard(routeId: activity.routeId!),
          ],
          const SizedBox(height: 28),

          // Action buttons
          ..._buildActionButtons(context, ref, activity),
        ],
      ),
    );
  }

  String _tryFormatDate(String raw, DateFormat fmt) {
    try {
      return fmt.format(DateTime.parse(raw));
    } catch (_) {
      return raw;
    }
  }

  List<Widget> _buildActionButtons(
    BuildContext context,
    WidgetRef ref,
    ActivityDefinition activity,
  ) {
    final widgets = <Widget>[];

    if (activity.state.toLowerCase() == 'draft') {
      widgets.add(
        SizedBox(
          width: double.infinity,
          child: ElevatedButton.icon(
            icon: const Icon(Icons.publish),
            label: const Text('Publish'),
            onPressed: () async {
              final repo = ref.read(activityRepositoryProvider);
              await repo.publishActivity(activity.id);
              ref.invalidate(activityDetailProvider(activity.id));
              ref.invalidate(activityListProvider);
            },
          ),
        ),
      );
    }

    if (activity.state.toLowerCase() == 'published') {
      widgets.add(
        SizedBox(
          width: double.infinity,
          child: ElevatedButton.icon(
            icon: const Icon(Icons.play_arrow),
            label: const Text('Create Instance'),
            onPressed: () async {
              final repo = ref.read(activityRepositoryProvider);
              await repo.createInstance(activity.id);
              if (context.mounted) {
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(content: Text('Instance created')),
                );
              }
            },
          ),
        ),
      );
      widgets.add(const SizedBox(height: 12));
      widgets.add(
        SizedBox(
          width: double.infinity,
          child: OutlinedButton.icon(
            icon: const Icon(Icons.archive_outlined),
            label: const Text('Deprecate'),
            style: OutlinedButton.styleFrom(
              foregroundColor: AppColors.warning,
              side: const BorderSide(color: AppColors.warning),
            ),
            onPressed: () async {
              final repo = ref.read(activityRepositoryProvider);
              await repo.deprecateActivity(activity.id);
              ref.invalidate(activityDetailProvider(activity.id));
              ref.invalidate(activityListProvider);
            },
          ),
        ),
      );
    }

    return widgets;
  }
}

// ---------------------------------------------------------------------------
// Helper widgets
// ---------------------------------------------------------------------------

class _StateBadge extends StatelessWidget {
  const _StateBadge({required this.state});
  final String state;

  @override
  Widget build(BuildContext context) {
    final (color, bg) = switch (state.toLowerCase()) {
      'draft' => (
        AppColors.warning,
        AppColors.warning.withValues(alpha: 0.12),
      ),
      'published' => (
        AppColors.success,
        AppColors.success.withValues(alpha: 0.12),
      ),
      'deprecated' => (
        AppColors.textSecondaryLight,
        AppColors.textSecondaryLight.withValues(alpha: 0.12),
      ),
      _ => (
        AppColors.info,
        AppColors.info.withValues(alpha: 0.12),
      ),
    };
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(20),
      ),
      child: Text(
        state[0].toUpperCase() + state.substring(1),
        style: TextStyle(
          color: color,
          fontSize: 13,
          fontWeight: FontWeight.w600,
        ),
      ),
    );
  }
}

class _InfoBadge extends StatelessWidget {
  const _InfoBadge({
    required this.icon,
    required this.label,
    required this.value,
  });
  final IconData icon;
  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
      decoration: BoxDecoration(
        color: theme.colorScheme.primaryContainer.withValues(alpha: 0.25),
        borderRadius: BorderRadius.circular(10),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: 16, color: theme.colorScheme.primary),
          const SizedBox(width: 6),
          Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                label,
                style: TextStyle(
                  fontSize: 10,
                  color: theme.colorScheme.primary,
                  fontWeight: FontWeight.w500,
                ),
              ),
              Text(
                value,
                style: TextStyle(
                  fontSize: 13,
                  color: theme.colorScheme.primary,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _MetaRow extends StatelessWidget {
  const _MetaRow({
    required this.icon,
    required this.label,
    required this.value,
  });
  final IconData icon;
  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Row(
        children: [
          Icon(icon, size: 18, color: AppColors.textSecondaryLight),
          const SizedBox(width: 8),
          Text(
            '$label: ',
            style: theme.textTheme.bodyMedium
                ?.copyWith(fontWeight: FontWeight.w500),
          ),
          Expanded(
            child: Text(
              value,
              style: theme.textTheme.bodyMedium
                  ?.copyWith(color: AppColors.textSecondaryLight),
            ),
          ),
        ],
      ),
    );
  }
}

class _RouteCard extends StatelessWidget {
  const _RouteCard({required this.routeId});

  final String routeId;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(
                  Icons.route_outlined,
                  color: theme.colorScheme.primary,
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    'Competition course attached',
                    style: theme.textTheme.titleSmall
                        ?.copyWith(fontWeight: FontWeight.w600),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Text(
              routeId,
              style: theme.textTheme.bodySmall
                  ?.copyWith(color: AppColors.textSecondaryLight),
            ),
            const SizedBox(height: 12),
            SizedBox(
              width: double.infinity,
              child: OutlinedButton.icon(
                onPressed: () {
                  Navigator.of(context).push(
                    MaterialPageRoute<void>(
                      builder: (_) => RouteDisplayScreen(routeId: routeId),
                    ),
                  );
                },
                icon: const Icon(Icons.map_outlined),
                label: const Text('View Route on Map'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _DetailShimmer extends StatelessWidget {
  const _DetailShimmer();

  @override
  Widget build(BuildContext context) {
    return Shimmer.fromColors(
      baseColor: Colors.grey.shade300,
      highlightColor: Colors.grey.shade100,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Container(
              width: 200,
              height: 28,
              decoration: BoxDecoration(
                color: Colors.white,
                borderRadius: BorderRadius.circular(8),
              ),
            ),
            const SizedBox(height: 16),
            Container(
              width: double.infinity,
              height: 60,
              decoration: BoxDecoration(
                color: Colors.white,
                borderRadius: BorderRadius.circular(8),
              ),
            ),
            const SizedBox(height: 16),
            Row(
              children: List.generate(
                3,
                (_) => Padding(
                  padding: const EdgeInsets.only(right: 8),
                  child: Container(
                    width: 80,
                    height: 32,
                    decoration: BoxDecoration(
                      color: Colors.white,
                      borderRadius: BorderRadius.circular(8),
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
