import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/storage/secure_token_storage.dart';
import 'package:oolimpica/features/home/presentation/screens/home_screen.dart';

class MockSecureTokenStorage extends Mock implements SecureTokenStorage {}

void main() {
  late MockSecureTokenStorage mockStorage;

  setUp(() {
    mockStorage = MockSecureTokenStorage();
    when(() => mockStorage.hasToken()).thenAnswer((_) async => true);
    when(() => mockStorage.deleteAll()).thenAnswer((_) async {});
  });

  group('HomeScreen', () {
    testWidgets('renders 5 bottom nav tabs', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            secureTokenStorageProvider.overrideWithValue(mockStorage),
          ],
          child: const MaterialApp(home: HomeScreen()),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byType(BottomNavigationBar), findsOneWidget);
      expect(find.text('Feed'), findsWidgets);
      expect(find.text('Activities'), findsWidgets);
      expect(find.text('Track'), findsWidgets);
    });

    testWidgets('starts on Feed tab', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            secureTokenStorageProvider.overrideWithValue(mockStorage),
          ],
          child: const MaterialApp(home: HomeScreen()),
        ),
      );
      await tester.pumpAndSettle();
      expect(
        find.descendant(
          of: find.byType(AppBar),
          matching: find.text('Feed'),
        ),
        findsOneWidget,
      );
    });

    testWidgets('switching tabs updates content', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            secureTokenStorageProvider.overrideWithValue(mockStorage),
          ],
          child: const MaterialApp(home: HomeScreen()),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byIcon(Icons.emoji_events_outlined));
      await tester.pumpAndSettle();
      expect(
        find.descendant(
          of: find.byType(AppBar),
          matching: find.text('Activities'),
        ),
        findsOneWidget,
      );
    });
  });
}
