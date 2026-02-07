import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/sync_service.dart';

/// Badge showing the number of unsynced changes.
/// Animates with a pulsing effect while syncing is in progress.
class PendingChangesBadge extends ConsumerStatefulWidget {
  const PendingChangesBadge({super.key, this.child});

  /// Optional child widget the badge wraps around (e.g. an icon).
  final Widget? child;

  @override
  ConsumerState<PendingChangesBadge> createState() =>
      _PendingChangesBadgeState();
}

class _PendingChangesBadgeState extends ConsumerState<PendingChangesBadge>
    with SingleTickerProviderStateMixin {
  late final AnimationController _pulseController;
  late final Animation<double> _pulseAnimation;

  @override
  void initState() {
    super.initState();
    _pulseController = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 800),
    );
    _pulseAnimation = Tween<double>(begin: 1.0, end: 1.3).animate(
      CurvedAnimation(parent: _pulseController, curve: Curves.easeInOut),
    );
  }

  @override
  void dispose() {
    _pulseController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final syncState = ref.watch(syncServiceProvider);
    final count = syncState.pendingCount;
    final isSyncing = syncState.status == SyncStatus.syncing;

    if (isSyncing && !_pulseController.isAnimating) {
      _pulseController.repeat(reverse: true);
    } else if (!isSyncing && _pulseController.isAnimating) {
      _pulseController.stop();
      _pulseController.reset();
    }

    if (count == 0) {
      return widget.child ?? const SizedBox.shrink();
    }

    final badge = ScaleTransition(
      scale: isSyncing ? _pulseAnimation : const AlwaysStoppedAnimation(1.0),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
        decoration: BoxDecoration(
          color: isSyncing ? Colors.blue : Colors.orange,
          borderRadius: BorderRadius.circular(10),
        ),
        constraints: const BoxConstraints(minWidth: 20, minHeight: 20),
        child: Text(
          '$count',
          style: const TextStyle(
            color: Colors.white,
            fontSize: 12,
            fontWeight: FontWeight.bold,
          ),
          textAlign: TextAlign.center,
        ),
      ),
    );

    if (widget.child != null) {
      return Stack(
        clipBehavior: Clip.none,
        children: [
          widget.child!,
          Positioned(right: -6, top: -6, child: badge),
        ],
      );
    }

    return badge;
  }
}
