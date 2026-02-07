import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/storage/secure_token_storage.dart';
import 'package:oolimpica/features/settings/presentation/screens/settings_screen.dart';

class MockSecureTokenStorage extends Mock implements SecureTokenStorage {}

void main() {
  late MockSecureTokenStorage mockStorage;

  setUp(() {
    mockStorage = MockSecureTokenStorage();
    when(() => mockStorage.hasToken()).thenAnswer((_) async => true);
    when(() => mockStorage.deleteAll()).thenAnswer((_) async {});
  });

  Widget buildSubject() {
    return ProviderScope(
      overrides: [
        secureTokenStorageProvider.overrideWithValue(mockStorage),
      ],
      child: const MaterialApp(home: SettingsScreen()),
    );
  }

  group('SettingsScreen', () {
    testWidgets('renders Settings title', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('Settings'), findsOneWidget);
    });

    testWidgets('shows Account section', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('Account'), findsOneWidget);
      expect(find.text('Email'), findsOneWidget);
      expect(find.text('Display Name'), findsOneWidget);
      expect(find.text('Avatar'), findsOneWidget);
    });

    testWidgets('shows Appearance section with theme toggle', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('Appearance'), findsOneWidget);
      expect(find.text('Theme'), findsOneWidget);
    });

    testWidgets('shows Notifications section with switch', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('Notifications'), findsOneWidget);
      expect(find.text('Push Notifications'), findsOneWidget);
      expect(find.byType(SwitchListTile), findsOneWidget);
    });

    testWidgets('shows Support section', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      await tester.scrollUntilVisible(
        find.text('Support Tickets'),
        200,
        scrollable: find.byType(Scrollable).first,
      );
      expect(find.text('Support'), findsOneWidget);
      expect(find.text('Support Tickets'), findsOneWidget);
    });

    testWidgets('shows About section', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      await tester.scrollUntilVisible(
        find.text('Licenses'),
        200,
        scrollable: find.byType(Scrollable).first,
      );
      expect(find.text('About'), findsOneWidget);
      expect(find.text('Version'), findsOneWidget);
      expect(find.text('0.1.0+1'), findsOneWidget);
      expect(find.text('Licenses'), findsOneWidget);
    });

    testWidgets('shows sign out button', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      await tester.scrollUntilVisible(
        find.text('Sign Out'),
        200,
        scrollable: find.byType(Scrollable).first,
      );
      expect(find.text('Sign Out'), findsOneWidget);
    });

    testWidgets('push notification toggle works', (tester) async {
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      final switchFinder = find.byType(Switch);
      expect(switchFinder, findsOneWidget);
      // starts enabled
      final switchWidget = tester.widget<Switch>(switchFinder);
      expect(switchWidget.value, true);
    });
  });
}
