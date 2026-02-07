import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/designer/data/models/wizard_state.dart';
import 'package:oolimpica/features/designer/presentation/screens/designer_wizard_screen.dart';

// ---------------------------------------------------------------------------
// Mocks
// ---------------------------------------------------------------------------

class MockDio extends Mock implements Dio {}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

Widget _buildApp({List<Override> overrides = const []}) {
  return ProviderScope(
    overrides: [
      // Provide a mock Dio so ActivityApi can be constructed without a real
      // HTTP client.
      apiClientProvider.overrideWithValue(MockDio()),
      ...overrides,
    ],
    child: const MaterialApp(
      home: DesignerWizardScreen(),
    ),
  );
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

void main() {
  group('DesignerWizardScreen', () {
    testWidgets('renders step indicator with 10 steps', (tester) async {
      await tester.pumpWidget(_buildApp());
      await tester.pumpAndSettle();

      // Each step indicator shows its 1-based number.
      for (var i = 1; i <= WizardState.totalSteps; i++) {
        expect(find.text('$i'), findsOneWidget);
      }
    });

    testWidgets('renders PageView', (tester) async {
      await tester.pumpWidget(_buildApp());
      await tester.pumpAndSettle();

      expect(find.byType(PageView), findsOneWidget);
    });

    testWidgets('renders Next button on first step', (tester) async {
      await tester.pumpWidget(_buildApp());
      await tester.pumpAndSettle();

      expect(find.text('Next'), findsOneWidget);
    });

    testWidgets('does not render Back button on first step', (tester) async {
      await tester.pumpWidget(_buildApp());
      await tester.pumpAndSettle();

      expect(find.text('Back'), findsNothing);
    });

    testWidgets('Next is disabled when step 0 is invalid', (tester) async {
      await tester.pumpWidget(_buildApp());
      await tester.pumpAndSettle();

      // Step 0 requires a sport selection — initially invalid.
      final nextButton = tester.widget<ElevatedButton>(
        find.widgetWithText(ElevatedButton, 'Next'),
      );
      expect(nextButton.onPressed, isNull);
    });

    testWidgets('renders app bar with title', (tester) async {
      await tester.pumpWidget(_buildApp());
      await tester.pumpAndSettle();

      expect(find.text('Activity Designer'), findsOneWidget);
    });

    testWidgets('first step shows sport selection content', (tester) async {
      await tester.pumpWidget(_buildApp());
      await tester.pumpAndSettle();

      expect(find.text('Select a Sport'), findsOneWidget);
    });

    testWidgets('renders close button in app bar', (tester) async {
      await tester.pumpWidget(_buildApp());
      await tester.pumpAndSettle();

      expect(find.byIcon(Icons.close), findsOneWidget);
    });
  });
}
