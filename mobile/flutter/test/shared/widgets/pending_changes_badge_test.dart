import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/core/network/connectivity_provider.dart';
import 'package:oolimpica/core/network/sync_service.dart';
import 'package:oolimpica/shared/widgets/pending_changes_badge.dart';

void main() {
  group('PendingChangesBadge', () {
    Widget buildWithOverrides({
      SyncState syncState = const SyncState(),
    }) {
      return ProviderScope(
        overrides: [
          syncServiceProvider.overrideWith((ref) {
            final dio = Dio(BaseOptions(baseUrl: 'http://localhost'));
            final notifier = SyncServiceNotifier(
              dio: dio,
              ref: ref,
              syncInterval: const Duration(hours: 999),
            );
            // Set the desired state by adding changes if needed
            return notifier;
          }),
          isOnlineProvider.overrideWithValue(true),
          connectivityProvider
              .overrideWith((ref) => Stream.value(true)),
          apiClientProvider.overrideWithValue(
            Dio(BaseOptions(baseUrl: 'http://localhost')),
          ),
        ],
        child: const MaterialApp(
          home: Scaffold(
            body: PendingChangesBadge(
              child: Icon(Icons.sync),
            ),
          ),
        ),
      );
    }

    testWidgets('shows nothing when no pending changes', (tester) async {
      await tester.pumpWidget(buildWithOverrides());
      await tester.pump();

      // Should show child icon, no badge count text
      expect(find.byIcon(Icons.sync), findsOneWidget);
      expect(find.text('0'), findsNothing);
    });

    testWidgets('shows badge count after adding changes', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            isOnlineProvider.overrideWithValue(true),
            connectivityProvider
                .overrideWith((ref) => Stream.value(true)),
            apiClientProvider.overrideWithValue(
              Dio(BaseOptions(baseUrl: 'http://localhost')),
            ),
          ],
          child: const MaterialApp(
            home: Scaffold(body: _BadgeTestWidget()),
          ),
        ),
      );
      await tester.pump();

      // After adding changes via the button
      await tester.tap(find.byType(ElevatedButton));
      await tester.pump();

      expect(find.text('1'), findsOneWidget);
    });

    testWidgets('renders without child', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            isOnlineProvider.overrideWithValue(true),
            connectivityProvider
                .overrideWith((ref) => Stream.value(true)),
            apiClientProvider.overrideWithValue(
              Dio(BaseOptions(baseUrl: 'http://localhost')),
            ),
          ],
          child: const MaterialApp(
            home: Scaffold(body: PendingChangesBadge()),
          ),
        ),
      );
      await tester.pump();

      // Should render without error
      expect(find.byType(PendingChangesBadge), findsOneWidget);
    });
  });
}

/// Helper widget to test adding changes via notifier.
class _BadgeTestWidget extends ConsumerWidget {
  const _BadgeTestWidget();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Column(
      children: [
        const PendingChangesBadge(child: Icon(Icons.sync)),
        ElevatedButton(
          onPressed: () {
            ref.read(syncServiceProvider.notifier).addChange(
                  entity: 'test',
                  operation: 'create',
                  data: {'key': 'value'},
                );
          },
          child: const Text('Add Change'),
        ),
      ],
    );
  }
}
