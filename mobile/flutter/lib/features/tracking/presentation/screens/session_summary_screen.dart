import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:oolimpica/core/theme/app_colors.dart';
import 'package:oolimpica/features/tracking/data/repositories/tracking_repository.dart';

class SessionSummaryScreen extends ConsumerWidget {
  const SessionSummaryScreen({
    required this.sessionId,
    required this.activityInstanceId,
    super.key,
  });

  final String sessionId;
  final String activityInstanceId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final trackingState = ref.watch(trackingStateProvider);
    final stats = trackingState.stats;

    return Scaffold(
      appBar: AppBar(
        title: const Text('Session Summary'),
        leading: IconButton(
          icon: const Icon(Icons.close),
          onPressed: () => context.go('/home'),
        ),
      ),
      body: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const SizedBox(height: 16),
            Text(
              'Great workout!',
              style: Theme.of(context).textTheme.headlineSmall?.copyWith(
                    fontWeight: FontWeight.w700,
                  ),
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 32),
            _SummaryCard(
              children: [
                _SummaryRow(
                  key: const Key('summary_distance'),
                  icon: Icons.straighten,
                  label: 'Total Distance',
                  value: _formatDistance(stats.distance),
                ),
                const Divider(),
                _SummaryRow(
                  key: const Key('summary_duration'),
                  icon: Icons.timer,
                  label: 'Duration',
                  value: _formatDuration(stats.duration),
                ),
                const Divider(),
                _SummaryRow(
                  key: const Key('summary_avg_speed'),
                  icon: Icons.speed,
                  label: 'Avg Speed',
                  value: '${(stats.avgSpeed * 3.6).toStringAsFixed(1)} km/h',
                ),
                const Divider(),
                _SummaryRow(
                  key: const Key('summary_max_speed'),
                  icon: Icons.flash_on,
                  label: 'Max Speed',
                  value: '${(stats.maxSpeed * 3.6).toStringAsFixed(1)} km/h',
                ),
              ],
            ),
            const Spacer(),
            ElevatedButton.icon(
              key: const Key('share_button'),
              onPressed: () {
                // Share placeholder — will integrate share_plus later
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(content: Text('Sharing coming soon!')),
                );
              },
              icon: const Icon(Icons.share),
              label: const Text('Share'),
            ),
            const SizedBox(height: 12),
            FilledButton.tonalIcon(
              key: const Key('section_compare_button'),
              onPressed: activityInstanceId.isEmpty
                  ? null
                  : () => context.push(
                        '/tracking/section-comparison?activity_instance_id=$activityInstanceId&current_session_id=$sessionId',
                      ),
              icon: const Icon(Icons.route),
              label: const Text('Compare Route Section'),
            ),
            const SizedBox(height: 12),
            OutlinedButton(
              key: const Key('done_button'),
              onPressed: () => context.go('/home'),
              child: const Text('Done'),
            ),
            const SizedBox(height: 24),
          ],
        ),
      ),
    );
  }

  String _formatDistance(double meters) {
    if (meters >= 1000) {
      return '${(meters / 1000).toStringAsFixed(2)} km';
    }
    return '${meters.toStringAsFixed(0)} m';
  }

  String _formatDuration(Duration d) {
    final hours = d.inHours.toString().padLeft(2, '0');
    final minutes = (d.inMinutes % 60).toString().padLeft(2, '0');
    final seconds = (d.inSeconds % 60).toString().padLeft(2, '0');
    return '$hours:$minutes:$seconds';
  }
}

class _SummaryCard extends StatelessWidget {
  const _SummaryCard({required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    return Card(
      elevation: 2,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 16),
        child: Column(children: children),
      ),
    );
  }
}

class _SummaryRow extends StatelessWidget {
  const _SummaryRow({
    required this.icon,
    required this.label,
    required this.value,
    super.key,
  });

  final IconData icon;
  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 8),
      child: Row(
        children: [
          Icon(icon, color: AppColors.primary, size: 22),
          const SizedBox(width: 12),
          Expanded(
            child: Text(
              label,
              style: Theme.of(context).textTheme.bodyLarge,
            ),
          ),
          Text(
            value,
            style: Theme.of(context).textTheme.bodyLarge?.copyWith(
                  fontWeight: FontWeight.w700,
                ),
          ),
        ],
      ),
    );
  }
}
