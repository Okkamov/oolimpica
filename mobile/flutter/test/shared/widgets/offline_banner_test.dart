import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/core/network/connectivity_provider.dart';
import 'package:oolimpica/shared/widgets/offline_banner.dart';

void main() {
  group('OfflineBanner', () {
    testWidgets('shows banner when offline', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            isOnlineProvider.overrideWithValue(false),
            connectivityProvider
                .overrideWith((ref) => Stream.value(false)),
          ],
          child: const MaterialApp(
            home: Scaffold(body: OfflineBanner()),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byIcon(Icons.cloud_off), findsOneWidget);
      expect(
        find.text("You're offline — changes will sync when connected"),
        findsOneWidget,
      );
    });

    testWidgets('hides banner when online', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            isOnlineProvider.overrideWithValue(true),
            connectivityProvider
                .overrideWith((ref) => Stream.value(true)),
          ],
          child: const MaterialApp(
            home: Scaffold(body: OfflineBanner()),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byIcon(Icons.cloud_off), findsNothing);
      expect(
        find.text("You're offline — changes will sync when connected"),
        findsNothing,
      );
    });

    testWidgets('shows SizedBox.shrink when online', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            isOnlineProvider.overrideWithValue(true),
            connectivityProvider
                .overrideWith((ref) => Stream.value(true)),
          ],
          child: const MaterialApp(
            home: Scaffold(body: OfflineBanner()),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byType(SizedBox), findsWidgets);
      expect(find.byType(MaterialBanner), findsNothing);
    });

    testWidgets('uses AnimatedSwitcher for transitions', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            isOnlineProvider.overrideWithValue(false),
            connectivityProvider
                .overrideWith((ref) => Stream.value(false)),
          ],
          child: const MaterialApp(
            home: Scaffold(body: OfflineBanner()),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byType(AnimatedSwitcher), findsOneWidget);
    });
  });
}
