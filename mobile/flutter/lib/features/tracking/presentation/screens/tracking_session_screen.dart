import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:oolimpica/core/theme/app_colors.dart';
import 'package:oolimpica/features/tracking/data/repositories/tracking_repository.dart';

class TrackingSessionScreen extends ConsumerStatefulWidget {
  const TrackingSessionScreen({
    required this.activityInstanceId,
    super.key,
  });

  final String activityInstanceId;

  @override
  ConsumerState<TrackingSessionScreen> createState() =>
      _TrackingSessionScreenState();
}

class _TrackingSessionScreenState
    extends ConsumerState<TrackingSessionScreen> {
  bool _initialized = false;

  @override
  void initState() {
    super.initState();
    // Start session after first frame so providers are ready.
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!_initialized) {
        _initialized = true;
        ref
            .read(trackingStateProvider.notifier)
            .startSession(widget.activityInstanceId);
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final trackingState = ref.watch(trackingStateProvider);
    final isActive = trackingState.status == TrackingStatus.active;
    final isPaused = trackingState.status == TrackingStatus.paused;
    final stats = trackingState.stats;

    return Scaffold(
      body: SafeArea(
        child: Column(
          children: [
            // Offline indicator placeholder
            if (trackingState.error != null)
              Container(
                width: double.infinity,
                color: AppColors.warning,
                padding: const EdgeInsets.symmetric(vertical: 6),
                child: const Text(
                  'Offline — points buffered locally',
                  textAlign: TextAlign.center,
                  style: TextStyle(
                    color: Colors.white,
                    fontWeight: FontWeight.w600,
                    fontSize: 13,
                  ),
                ),
              ),

            const Spacer(),

            // Timer / Duration
            Text(
              _formatDuration(stats.duration),
              key: const Key('duration_text'),
              style: Theme.of(context).textTheme.displayMedium?.copyWith(
                    fontWeight: FontWeight.w700,
                    fontFeatures: const [FontFeature.tabularFigures()],
                  ),
            ),
            const SizedBox(height: 32),

            // Stats grid
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 24),
              child: Row(
                children: [
                  _StatTile(
                    key: const Key('distance_tile'),
                    label: 'Distance',
                    value: _formatDistance(stats.distance),
                    unit: stats.distance >= 1000 ? 'km' : 'm',
                  ),
                  _StatTile(
                    key: const Key('speed_tile'),
                    label: 'Speed',
                    value: _formatSpeed(stats.currentSpeed),
                    unit: 'km/h',
                  ),
                  _StatTile(
                    key: const Key('avg_speed_tile'),
                    label: 'Avg Speed',
                    value: _formatSpeed(stats.avgSpeed),
                    unit: 'km/h',
                  ),
                ],
              ),
            ),

            const Spacer(),

            // Control buttons
            Padding(
              padding: const EdgeInsets.only(bottom: 48, left: 24, right: 24),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                children: [
                  if (isActive)
                    _ControlButton(
                      key: const Key('pause_button'),
                      icon: Icons.pause,
                      label: 'Pause',
                      color: AppColors.warning,
                      onPressed: () =>
                          ref.read(trackingStateProvider.notifier).pause(),
                    ),
                  if (isPaused)
                    _ControlButton(
                      key: const Key('resume_button'),
                      icon: Icons.play_arrow,
                      label: 'Resume',
                      color: AppColors.success,
                      onPressed: () =>
                          ref.read(trackingStateProvider.notifier).resume(),
                    ),
                  if (isActive || isPaused)
                    _ControlButton(
                      key: const Key('stop_button'),
                      icon: Icons.stop,
                      label: 'Stop',
                      color: AppColors.error,
                      onPressed: () => _confirmStop(context),
                    ),
                  if (!isActive && !isPaused)
                    _ControlButton(
                      key: const Key('start_button'),
                      icon: Icons.play_arrow,
                      label: 'Start',
                      color: AppColors.success,
                      onPressed: () => ref
                          .read(trackingStateProvider.notifier)
                          .startSession(widget.activityInstanceId),
                    ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Future<void> _confirmStop(BuildContext context) async {
    final navigator = GoRouter.of(context);
    final confirm = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Stop Session?'),
        content:
            const Text('Are you sure you want to stop this tracking session?'),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: const Text('Cancel'),
          ),
          TextButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: const Text('Stop'),
          ),
        ],
      ),
    );
    if (confirm == true && mounted) {
      final session =
          await ref.read(trackingStateProvider.notifier).stop();
      if (session != null && mounted) {
        navigator.go(
          '/tracking/summary/${session.id}?activity_instance_id=${widget.activityInstanceId}',
        );
      }
    }
  }

  String _formatDuration(Duration d) {
    final hours = d.inHours.toString().padLeft(2, '0');
    final minutes = (d.inMinutes % 60).toString().padLeft(2, '0');
    final seconds = (d.inSeconds % 60).toString().padLeft(2, '0');
    return '$hours:$minutes:$seconds';
  }

  String _formatDistance(double meters) {
    if (meters >= 1000) {
      return (meters / 1000).toStringAsFixed(2);
    }
    return meters.toStringAsFixed(0);
  }

  String _formatSpeed(double metersPerSecond) {
    return (metersPerSecond * 3.6).toStringAsFixed(1);
  }
}

class _StatTile extends StatelessWidget {
  const _StatTile({
    required this.label,
    required this.value,
    required this.unit,
    super.key,
  });

  final String label;
  final String value;
  final String unit;

  @override
  Widget build(BuildContext context) {
    return Expanded(
      child: Column(
        children: [
          Text(
            value,
            style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                  fontWeight: FontWeight.w700,
                  fontFeatures: const [FontFeature.tabularFigures()],
                ),
          ),
          const SizedBox(height: 4),
          Text(
            unit,
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: AppColors.textSecondaryLight,
                ),
          ),
          const SizedBox(height: 2),
          Text(
            label,
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: AppColors.textSecondaryLight,
                  fontWeight: FontWeight.w600,
                ),
          ),
        ],
      ),
    );
  }
}

class _ControlButton extends StatelessWidget {
  const _ControlButton({
    required this.icon,
    required this.label,
    required this.color,
    required this.onPressed,
    super.key,
  });

  final IconData icon;
  final String label;
  final Color color;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        FloatingActionButton(
          heroTag: label,
          backgroundColor: color,
          foregroundColor: Colors.white,
          onPressed: onPressed,
          child: Icon(icon, size: 32),
        ),
        const SizedBox(height: 8),
        Text(
          label,
          style: Theme.of(context).textTheme.bodySmall?.copyWith(
                fontWeight: FontWeight.w600,
              ),
        ),
      ],
    );
  }
}
