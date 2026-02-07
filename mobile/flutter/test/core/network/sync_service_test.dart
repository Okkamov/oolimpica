import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/core/network/connectivity_provider.dart';
import 'package:oolimpica/core/network/sync_service.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late ProviderContainer container;

  setUp(() {
    mockDio = MockDio();
    registerFallbackValue(RequestOptions(path: ''));
  });

  ProviderContainer createContainer({bool isOnline = true}) {
    final c = ProviderContainer(
      overrides: [
        apiClientProvider.overrideWithValue(mockDio),
        isOnlineProvider.overrideWithValue(isOnline),
        connectivityProvider
            .overrideWith((ref) => Stream.value(isOnline)),
      ],
    );
    return c;
  }

  tearDown(() {
    container.dispose();
  });

  group('SyncServiceNotifier', () {
    test('initial state has no pending changes', () {
      container = createContainer();
      final state = container.read(syncServiceProvider);

      expect(state.pendingCount, 0);
      expect(state.hasPending, isFalse);
      expect(state.status, SyncStatus.idle);
      expect(state.lastSyncedAt, isNull);
    });

    test('addChange adds to pending list', () {
      container = createContainer();
      final notifier = container.read(syncServiceProvider.notifier);

      notifier.addChange(
        entity: 'activity',
        operation: 'create',
        data: {'name': 'Run'},
      );

      final state = container.read(syncServiceProvider);
      expect(state.pendingCount, 1);
      expect(state.hasPending, isTrue);
      expect(state.pendingChanges.first.entity, 'activity');
    });

    test('addChange adds multiple changes', () {
      container = createContainer();
      final notifier = container.read(syncServiceProvider.notifier);

      notifier.addChange(
          entity: 'activity', operation: 'create', data: {'name': 'Run'},);
      notifier.addChange(
          entity: 'score', operation: 'update', data: {'value': 10},);

      expect(container.read(syncServiceProvider).pendingCount, 2);
    });

    test('syncAll does nothing when there are no pending changes', () async {
      container = createContainer();
      final notifier = container.read(syncServiceProvider.notifier);

      await notifier.syncAll();

      verifyNever(() => mockDio.post<dynamic>(any(), data: any(named: 'data')));
      expect(container.read(syncServiceProvider).status, SyncStatus.idle);
    });

    test('syncAll does nothing when offline', () async {
      container = createContainer(isOnline: false);
      final notifier = container.read(syncServiceProvider.notifier);

      notifier.addChange(
        entity: 'activity',
        operation: 'create',
        data: {'name': 'Run'},
      );

      await notifier.syncAll();

      verifyNever(() => mockDio.post<dynamic>(any(), data: any(named: 'data')));
      expect(container.read(syncServiceProvider).pendingCount, 1);
    });

    test('syncAll clears pending on success', () async {
      container = createContainer();
      final notifier = container.read(syncServiceProvider.notifier);

      when(() => mockDio.post<Map<String, dynamic>>(any(), data: any(named: 'data'))).thenAnswer(
        (_) async => Response<Map<String, dynamic>>(
          requestOptions: RequestOptions(path: '/sync'),
          statusCode: 200,
          data: {'ok': true},
        ),
      );

      notifier.addChange(
        entity: 'activity',
        operation: 'create',
        data: {'name': 'Run'},
      );

      await notifier.syncAll();

      final state = container.read(syncServiceProvider);
      expect(state.pendingCount, 0);
      expect(state.status, SyncStatus.idle);
      expect(state.lastSyncedAt, isNotNull);
    });

    test('syncAll sets error status on DioException', () async {
      container = createContainer();
      final notifier = container.read(syncServiceProvider.notifier);

      when(() => mockDio.post<Map<String, dynamic>>(any(), data: any(named: 'data'))).thenThrow(
        DioException(
          requestOptions: RequestOptions(path: '/sync'),
          message: 'Network error',
        ),
      );

      notifier.addChange(
        entity: 'activity',
        operation: 'create',
        data: {'name': 'Run'},
      );

      await notifier.syncAll();

      final state = container.read(syncServiceProvider);
      expect(state.status, SyncStatus.error);
      expect(state.errorMessage, 'Network error');
      expect(state.pendingCount, 1); // changes preserved
    });
  });

  group('PendingChange', () {
    test('toJson serialises correctly', () {
      final now = DateTime(2025, 1, 15, 10, 30);
      final change = PendingChange(
        entity: 'activity',
        operation: 'create',
        data: {'name': 'Run'},
        createdAt: now,
      );

      final json = change.toJson();
      expect(json['entity'], 'activity');
      expect(json['operation'], 'create');
      expect(json['data'], {'name': 'Run'});
      expect(json['createdAt'], now.toIso8601String());
    });
  });

  group('SyncState', () {
    test('copyWith preserves values when not overridden', () {
      final now = DateTime.now();
      final state = SyncState(
        pendingChanges: [
          PendingChange(
              entity: 'a', operation: 'create', data: {}, createdAt: now,),
        ],
        status: SyncStatus.syncing,
        lastSyncedAt: now,
        errorMessage: 'oops',
      );

      final copied = state.copyWith();
      expect(copied.pendingCount, 1);
      expect(copied.status, SyncStatus.syncing);
      expect(copied.lastSyncedAt, now);
      // errorMessage is null because copyWith clears it unless explicitly set
    });
  });
}
