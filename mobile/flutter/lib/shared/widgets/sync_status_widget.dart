import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/sync_service.dart';

/// Widget that shows the current sync status:
/// - "Last synced X min ago" when idle
/// - A progress indicator during active sync
/// - Error text when sync fails
class SyncStatusWidget extends ConsumerWidget {
  const SyncStatusWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final syncState = ref.watch(syncServiceProvider);
    final theme = Theme.of(context);

    return switch (syncState.status) {
      SyncStatus.syncing => Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            const SizedBox(
              width: 14,
              height: 14,
              child: CircularProgressIndicator(strokeWidth: 2),
            ),
            const SizedBox(width: 8),
            Text(
              'Syncing…',
              style: theme.textTheme.bodySmall,
            ),
          ],
        ),
      SyncStatus.error => Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(
                Icons.error_outline,
                size: 14,
                color: theme.colorScheme.error,
              ),
            const SizedBox(width: 4),
            Text(
              syncState.errorMessage ?? 'Sync failed',
              style: theme.textTheme.bodySmall
                  ?.copyWith(color: theme.colorScheme.error),
            ),
          ],
        ),
      SyncStatus.idle => Text(
          _lastSyncText(syncState.lastSyncedAt),
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurface.withValues(alpha: 0.6),
          ),
        ),
    };
  }

  String _lastSyncText(DateTime? lastSynced) {
    if (lastSynced == null) return 'Not yet synced';
    final diff = DateTime.now().difference(lastSynced);
    if (diff.inSeconds < 60) return 'Just synced';
    if (diff.inMinutes < 60) return 'Last synced ${diff.inMinutes} min ago';
    if (diff.inHours < 24) return 'Last synced ${diff.inHours} hr ago';
    return 'Last synced ${diff.inDays} day(s) ago';
  }
}
