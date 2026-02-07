import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/core/network/connectivity_provider.dart';

/// Represents a single pending change to be synced with the server.
class PendingChange {
  PendingChange({
    required this.entity,
    required this.operation,
    required this.data,
    DateTime? createdAt,
  }) : createdAt = createdAt ?? DateTime.now();

  final String entity;
  final String operation;
  final Map<String, dynamic> data;
  final DateTime createdAt;

  Map<String, dynamic> toJson() => {
        'entity': entity,
        'operation': operation,
        'data': data,
        'createdAt': createdAt.toIso8601String(),
      };
}

/// Tracks the current state of synchronisation.
enum SyncStatus { idle, syncing, error }

/// In-memory sync state exposed via Riverpod.
class SyncState {
  const SyncState({
    this.pendingChanges = const [],
    this.status = SyncStatus.idle,
    this.lastSyncedAt,
    this.errorMessage,
  });

  final List<PendingChange> pendingChanges;
  final SyncStatus status;
  final DateTime? lastSyncedAt;
  final String? errorMessage;

  int get pendingCount => pendingChanges.length;
  bool get hasPending => pendingChanges.isNotEmpty;

  SyncState copyWith({
    List<PendingChange>? pendingChanges,
    SyncStatus? status,
    DateTime? lastSyncedAt,
    String? errorMessage,
  }) {
    return SyncState(
      pendingChanges: pendingChanges ?? this.pendingChanges,
      status: status ?? this.status,
      lastSyncedAt: lastSyncedAt ?? this.lastSyncedAt,
      errorMessage: errorMessage,
    );
  }
}

/// Notifier that manages the sync queue and background timer.
class SyncServiceNotifier extends StateNotifier<SyncState> {
  SyncServiceNotifier({
    required this.dio,
    required this.ref,
    this.syncInterval = const Duration(seconds: 60),
  }) : super(const SyncState()) {
    _startBackgroundSync();
  }

  final Dio dio;
  final Ref ref;
  final Duration syncInterval;
  Timer? _timer;

  /// Queue a new change to be synced.
  void addChange({
    required String entity,
    required String operation,
    required Map<String, dynamic> data,
  }) {
    final change = PendingChange(
      entity: entity,
      operation: operation,
      data: data,
    );
    state = state.copyWith(
      pendingChanges: [...state.pendingChanges, change],
    );
  }

  /// Attempt to sync all pending changes with the server.
  Future<void> syncAll() async {
    if (state.pendingChanges.isEmpty) return;

    final isOnline = ref.read(isOnlineProvider);
    if (!isOnline) return;

    state = state.copyWith(status: SyncStatus.syncing, errorMessage: null);

    try {
      await dio.post<Map<String, dynamic>>(
        '/sync',
        data: {
          'changes': state.pendingChanges.map((c) => c.toJson()).toList(),
        },
      );

      state = state.copyWith(
        pendingChanges: [],
        status: SyncStatus.idle,
        lastSyncedAt: DateTime.now(),
      );
    } on DioException catch (e) {
      state = state.copyWith(
        status: SyncStatus.error,
        errorMessage: e.message ?? 'Sync failed',
      );
    }
  }

  void _startBackgroundSync() {
    _timer = Timer.periodic(syncInterval, (_) => syncAll());
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }
}

final syncServiceProvider =
    StateNotifierProvider<SyncServiceNotifier, SyncState>((ref) {
  final dio = ref.watch(apiClientProvider);
  return SyncServiceNotifier(dio: dio, ref: ref);
});
