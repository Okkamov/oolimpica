import 'package:collection/collection.dart';
import 'package:flutter/material.dart';
import 'package:flutter_map/flutter_map.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:latlong2/latlong.dart';
import 'package:oolimpica/core/theme/app_colors.dart';
import 'package:oolimpica/features/maps/presentation/widgets/oolimpica_map.dart';
import 'package:oolimpica/features/tracking/data/api/tracking_api.dart';
import 'package:oolimpica/features/tracking/data/models/tracking_comparison_models.dart';

final sectionComparisonContextProvider =
    FutureProvider.family<RouteSectionComparisonContext, String>((
      ref,
      activityInstanceId,
    ) async {
      final api = ref.read(trackingApiProvider);
      return api.getSectionContext(activityInstanceId);
    });

final sectionComparisonResultProvider =
    FutureProvider.family<RouteSectionComparisonResult, (String, String, String)>((
      ref,
      query,
    ) async {
      final api = ref.read(trackingApiProvider);
      return api.compareSection(
        activityInstanceId: query.$1,
        startCheckpointId: query.$2,
        endCheckpointId: query.$3,
      );
    });

class RouteSectionComparisonScreen extends ConsumerStatefulWidget {
  const RouteSectionComparisonScreen({
    required this.activityInstanceId,
    this.currentSessionId,
    super.key,
  });

  final String activityInstanceId;
  final String? currentSessionId;

  @override
  ConsumerState<RouteSectionComparisonScreen> createState() =>
      _RouteSectionComparisonScreenState();
}

class _RouteSectionComparisonScreenState
    extends ConsumerState<RouteSectionComparisonScreen> {
  String? _startCheckpointId;
  String? _endCheckpointId;

  @override
  Widget build(BuildContext context) {
    final asyncContext = ref.watch(
      sectionComparisonContextProvider(widget.activityInstanceId),
    );

    return Scaffold(
      appBar: AppBar(
        title: const Text('Route Section Comparison'),
      ),
      body: asyncContext.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (error, _) => _ErrorState(
          message: 'Failed to load comparison context',
          onRetry: () => ref.invalidate(
            sectionComparisonContextProvider(widget.activityInstanceId),
          ),
        ),
        data: (contextData) {
          if (contextData.checkpoints.length < 2) {
            return const _ErrorState(
              message: 'This route does not have enough checkpoints yet.',
              onRetry: null,
            );
          }

          _ensureSelection(contextData);
          if (_startCheckpointId == null || _endCheckpointId == null) {
            return const Center(child: CircularProgressIndicator());
          }

          final selectedStart = contextData.checkpoints.firstWhere(
            (checkpoint) => checkpoint.id == _startCheckpointId,
          );
          final selectedEnd = contextData.checkpoints.firstWhere(
            (checkpoint) => checkpoint.id == _endCheckpointId,
          );
          final highlightedPoints = _highlightedRoutePoints(
            contextData.waypoints,
            selectedStart,
            selectedEnd,
          );
          final asyncComparison = ref.watch(
            sectionComparisonResultProvider((
              widget.activityInstanceId,
              selectedStart.id,
              selectedEnd.id,
            ),),
          );

          return Column(
            children: [
              Expanded(
                flex: 5,
                child: Stack(
                  children: [
                    OolimpicaMap(
                      center: contextData.waypoints.isNotEmpty
                          ? contextData.waypoints[contextData.waypoints.length ~/ 2]
                          : const LatLng(0, 0),
                      zoom: 13,
                      routePoints: contextData.waypoints,
                      routeColor: AppColors.textSecondaryLight.withValues(
                        alpha: 0.5,
                      ),
                      highlightedRoutePoints: highlightedPoints,
                      highlightedRouteColor: AppColors.primary,
                      extraMarkers: _checkpointMarkers(
                        contextData.checkpoints,
                        selectedStart,
                        selectedEnd,
                      ),
                      showZoomControls: false,
                    ),
                    Positioned(
                      left: 16,
                      right: 16,
                      bottom: 16,
                      child: Card(
                        child: Padding(
                          padding: const EdgeInsets.all(16),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Text(
                                contextData.routeName,
                                style: Theme.of(context).textTheme.titleMedium,
                              ),
                              const SizedBox(height: 8),
                              Text(
                                '${selectedStart.name} -> ${selectedEnd.name}',
                                style: Theme.of(context).textTheme.bodyMedium,
                              ),
                              const SizedBox(height: 4),
                              Text(
                                _formatSectionMeta(selectedStart, selectedEnd),
                                style: Theme.of(context).textTheme.bodySmall
                                    ?.copyWith(
                                      color: AppColors.textSecondaryLight,
                                    ),
                              ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
              Expanded(
                flex: 6,
                child: ListView(
                  padding: const EdgeInsets.all(16),
                  children: [
                    _CheckpointSelectorCard(
                      checkpoints: contextData.checkpoints,
                      startCheckpointId: selectedStart.id,
                      endCheckpointId: selectedEnd.id,
                      onStartChanged: (value) {
                        if (value == null) return;
                        setState(() {
                          _startCheckpointId = value;
                          if (!_isValidSelection(contextData)) {
                            _endCheckpointId = _nextCheckpointId(
                              contextData,
                              value,
                            );
                          }
                        });
                      },
                      onEndChanged: (value) {
                        if (value == null) return;
                        setState(() => _endCheckpointId = value);
                      },
                    ),
                    const SizedBox(height: 16),
                    asyncComparison.when(
                      loading: () =>
                          const Center(child: CircularProgressIndicator()),
                      error: (error, _) => _ErrorState(
                        message: 'Failed to load section rankings',
                        onRetry: () => ref.invalidate(
                          sectionComparisonResultProvider((
                            widget.activityInstanceId,
                            selectedStart.id,
                            selectedEnd.id,
                          ),),
                        ),
                      ),
                      data: (comparison) {
                        final currentEntry = widget.currentSessionId == null
                            ? null
                            : comparison.entries
                                  .where(
                                    (entry) =>
                                        entry.sessionId == widget.currentSessionId,
                                  )
                                  .firstOrNull;
                        return Column(
                          children: [
                            if (currentEntry != null) ...[
                              _MyResultCard(
                                entry: currentEntry,
                                leaderElapsedSeconds: comparison
                                    .entries
                                    .firstOrNull
                                    ?.elapsedSeconds,
                              ),
                              const SizedBox(height: 16),
                            ],
                            _LeaderboardCard(
                              comparison: comparison,
                              currentSessionId: widget.currentSessionId,
                            ),
                          ],
                        );
                      },
                    ),
                  ],
                ),
              ),
            ],
          );
        },
      ),
    );
  }

  void _ensureSelection(RouteSectionComparisonContext contextData) {
    if (_startCheckpointId != null &&
        _endCheckpointId != null &&
        _isValidSelection(contextData)) {
      return;
    }
    if (contextData.checkpoints.length < 2) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      setState(() {
        _startCheckpointId = contextData.checkpoints.first.id;
        _endCheckpointId = contextData.checkpoints[1].id;
      });
    });
  }

  bool _isValidSelection(RouteSectionComparisonContext contextData) {
    final startIndex = contextData.checkpoints.indexWhere(
      (checkpoint) => checkpoint.id == _startCheckpointId,
    );
    final endIndex = contextData.checkpoints.indexWhere(
      (checkpoint) => checkpoint.id == _endCheckpointId,
    );
    return startIndex >= 0 && endIndex > startIndex;
  }

  String _nextCheckpointId(
    RouteSectionComparisonContext contextData,
    String startCheckpointId,
  ) {
    final startIndex = contextData.checkpoints.indexWhere(
      (checkpoint) => checkpoint.id == startCheckpointId,
    );
    if (startIndex >= 0 && startIndex + 1 < contextData.checkpoints.length) {
      return contextData.checkpoints[startIndex + 1].id;
    }
    return contextData.checkpoints.last.id;
  }

  List<LatLng> _highlightedRoutePoints(
    List<LatLng> waypoints,
    RouteCheckpoint start,
    RouteCheckpoint end,
  ) {
    if (waypoints.isEmpty) return const [];
    if (end.waypointIndex <= start.waypointIndex) return const [];
    final startIndex = start.waypointIndex.clamp(0, waypoints.length - 1);
    final endIndex = end.waypointIndex.clamp(0, waypoints.length - 1);
    return waypoints.sublist(startIndex, endIndex + 1);
  }

  List<Marker> _checkpointMarkers(
    List<RouteCheckpoint> checkpoints,
    RouteCheckpoint start,
    RouteCheckpoint end,
  ) {
    return checkpoints.map((checkpoint) {
      final isStart = checkpoint.id == start.id;
      final isEnd = checkpoint.id == end.id;
      final color = isStart
          ? AppColors.success
          : isEnd
          ? AppColors.error
          : AppColors.secondary;

      return Marker(
        point: checkpoint.latLng,
        width: 40,
        height: 40,
        child: Tooltip(
          message: checkpoint.name,
          child: Icon(
            isStart || isEnd ? Icons.flag : Icons.radio_button_checked,
            color: color,
            size: 28,
          ),
        ),
      );
    }).toList();
  }

  String _formatSectionMeta(RouteCheckpoint start, RouteCheckpoint end) {
    final lengthMeters = (end.distanceMeters - start.distanceMeters) < 0
        ? 0.0
        : (end.distanceMeters - start.distanceMeters);
    if (lengthMeters >= 1000) {
      return 'Section length ${(lengthMeters / 1000).toStringAsFixed(2)} km';
    }
    return 'Section length ${lengthMeters.toStringAsFixed(0)} m';
  }
}

class _CheckpointSelectorCard extends StatelessWidget {
  const _CheckpointSelectorCard({
    required this.checkpoints,
    required this.startCheckpointId,
    required this.endCheckpointId,
    required this.onStartChanged,
    required this.onEndChanged,
  });

  final List<RouteCheckpoint> checkpoints;
  final String startCheckpointId;
  final String endCheckpointId;
  final ValueChanged<String?> onStartChanged;
  final ValueChanged<String?> onEndChanged;

  @override
  Widget build(BuildContext context) {
    final startIndex = checkpoints.indexWhere(
      (checkpoint) => checkpoint.id == startCheckpointId,
    );
    final endOptions = checkpoints.skip(startIndex + 1).toList();

    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Section',
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 12),
            DropdownButtonFormField<String>(
              key: const Key('section_start_dropdown'),
              value: startCheckpointId,
              decoration: const InputDecoration(labelText: 'Start checkpoint'),
              items: checkpoints
                  .take(checkpoints.length - 1)
                  .map(
                    (checkpoint) => DropdownMenuItem<String>(
                      value: checkpoint.id,
                      child: Text(checkpoint.name),
                    ),
                  )
                  .toList(),
              onChanged: onStartChanged,
            ),
            const SizedBox(height: 12),
            DropdownButtonFormField<String>(
              key: const Key('section_end_dropdown'),
              value: endOptions.any((checkpoint) => checkpoint.id == endCheckpointId)
                  ? endCheckpointId
                  : endOptions.first.id,
              decoration: const InputDecoration(labelText: 'End checkpoint'),
              items: endOptions
                  .map(
                    (checkpoint) => DropdownMenuItem<String>(
                      value: checkpoint.id,
                      child: Text(checkpoint.name),
                    ),
                  )
                  .toList(),
              onChanged: onEndChanged,
            ),
          ],
        ),
      ),
    );
  }
}

class _LeaderboardCard extends StatelessWidget {
  const _LeaderboardCard({
    required this.comparison,
    required this.currentSessionId,
  });

  final RouteSectionComparisonResult comparison;
  final String? currentSessionId;

  @override
  Widget build(BuildContext context) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Leaderboard',
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 8),
            Text(
              '${comparison.startCheckpoint.name} -> ${comparison.endCheckpoint.name}',
              style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                    color: AppColors.textSecondaryLight,
                  ),
            ),
            const SizedBox(height: 12),
            Text(
              '${comparison.entries.length} completed result${comparison.entries.length == 1 ? '' : 's'}',
              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                    color: AppColors.textSecondaryLight,
                  ),
            ),
            const SizedBox(height: 8),
            if (comparison.entries.isEmpty)
              const Text('No completed results yet for this section.')
            else
              ...comparison.entries.map(
                (entry) {
                  final isCurrent = currentSessionId != null &&
                      entry.sessionId == currentSessionId;
                  return Container(
                    margin: const EdgeInsets.only(bottom: 8),
                    decoration: BoxDecoration(
                      color: isCurrent
                          ? AppColors.primary.withValues(alpha: 0.08)
                          : null,
                      borderRadius: BorderRadius.circular(12),
                      border: isCurrent
                          ? Border.all(
                              color: AppColors.primary.withValues(alpha: 0.3),
                            )
                          : null,
                    ),
                    child: ListTile(
                      dense: true,
                      contentPadding: const EdgeInsets.symmetric(
                        horizontal: 12,
                        vertical: 2,
                      ),
                      leading: CircleAvatar(
                        backgroundColor:
                            AppColors.primary.withValues(alpha: 0.12),
                        child: Text('${entry.rank}'),
                      ),
                      title: Text(
                        isCurrent
                            ? '${entry.displayName} (You)'
                            : entry.displayName,
                      ),
                      subtitle: Text(entry.userId),
                      trailing: Text(
                        _formatElapsed(entry.elapsedSeconds),
                        style: Theme.of(context).textTheme.titleSmall?.copyWith(
                              fontWeight: FontWeight.w700,
                            ),
                      ),
                    ),
                  );
                },
              ),
          ],
        ),
      ),
    );
  }

  String _formatElapsed(double seconds) {
    final duration = Duration(milliseconds: (seconds * 1000).round());
    final minutes = duration.inMinutes.remainder(60).toString().padLeft(2, '0');
    final secs = duration.inSeconds.remainder(60).toString().padLeft(2, '0');
    final millis = (duration.inMilliseconds % 1000 ~/ 10).toString().padLeft(2, '0');
    if (duration.inHours > 0) {
      final hours = duration.inHours.toString().padLeft(2, '0');
      return '$hours:$minutes:$secs.$millis';
    }
    return '$minutes:$secs.$millis';
  }
}

class _MyResultCard extends StatelessWidget {
  const _MyResultCard({
    required this.entry,
    required this.leaderElapsedSeconds,
  });

  final RouteSectionComparisonEntry entry;
  final double? leaderElapsedSeconds;

  @override
  Widget build(BuildContext context) {
    final deltaSeconds = leaderElapsedSeconds == null
        ? null
        : ((entry.elapsedSeconds - leaderElapsedSeconds!) < 0
              ? 0.0
              : (entry.elapsedSeconds - leaderElapsedSeconds!));

    return Card(
      color: AppColors.primary.withValues(alpha: 0.08),
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Your Result',
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 12),
            Row(
              children: [
                Expanded(
                  child: _MetricTile(
                    label: 'Rank',
                    value: '#${entry.rank}',
                  ),
                ),
                Expanded(
                  child: _MetricTile(
                    label: 'Time',
                    value: _formatElapsed(entry.elapsedSeconds),
                  ),
                ),
                Expanded(
                  child: _MetricTile(
                    label: 'Gap',
                    value: deltaSeconds == null
                        ? '--'
                        : '+${_formatElapsed(deltaSeconds)}',
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  String _formatElapsed(double seconds) {
    final duration = Duration(milliseconds: (seconds * 1000).round());
    final minutes = duration.inMinutes.remainder(60).toString().padLeft(2, '0');
    final secs = duration.inSeconds.remainder(60).toString().padLeft(2, '0');
    final millis = (duration.inMilliseconds % 1000 ~/ 10).toString().padLeft(2, '0');
    if (duration.inHours > 0) {
      final hours = duration.inHours.toString().padLeft(2, '0');
      return '$hours:$minutes:$secs.$millis';
    }
    return '$minutes:$secs.$millis';
  }
}

class _MetricTile extends StatelessWidget {
  const _MetricTile({
    required this.label,
    required this.value,
  });

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          label,
          style: Theme.of(context).textTheme.bodySmall?.copyWith(
                color: AppColors.textSecondaryLight,
              ),
        ),
        const SizedBox(height: 4),
        Text(
          value,
          style: Theme.of(context).textTheme.titleMedium?.copyWith(
                fontWeight: FontWeight.w700,
              ),
        ),
      ],
    );
  }
}

class _ErrorState extends StatelessWidget {
  const _ErrorState({
    required this.message,
    required this.onRetry,
  });

  final String message;
  final VoidCallback? onRetry;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(message),
          if (onRetry != null) ...[
            const SizedBox(height: 12),
            FilledButton.tonal(
              onPressed: onRetry,
              child: const Text('Retry'),
            ),
          ],
        ],
      ),
    );
  }
}
