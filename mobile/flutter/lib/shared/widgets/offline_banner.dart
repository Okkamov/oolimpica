import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/connectivity_provider.dart';

/// Persistent banner displayed when the device is offline.
/// Automatically hides when connectivity is restored.
class OfflineBanner extends ConsumerWidget {
  const OfflineBanner({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final isOnline = ref.watch(isOnlineProvider);

    return AnimatedSwitcher(
      duration: const Duration(milliseconds: 300),
      child: isOnline
          ? const SizedBox.shrink()
          : MaterialBanner(
              key: const ValueKey('offline_banner'),
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              leading: const Icon(Icons.cloud_off, color: Colors.white),
              backgroundColor: Colors.orange.shade800,
              content: const Text(
                "You're offline — changes will sync when connected",
                style: TextStyle(color: Colors.white),
              ),
              actions: const [SizedBox.shrink()],
            ),
    );
  }
}
