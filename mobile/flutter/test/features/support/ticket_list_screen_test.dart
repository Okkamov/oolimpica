import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/features/support/data/api/support_api.dart';
import 'package:oolimpica/features/support/data/models/support_models.dart';
import 'package:oolimpica/features/support/presentation/screens/ticket_list_screen.dart';

class MockSupportApi extends Mock implements SupportApi {}

void main() {
  late MockSupportApi mockApi;

  setUp(() {
    mockApi = MockSupportApi();
  });

  Widget buildSubject() {
    return ProviderScope(
      overrides: [
        supportApiProvider.overrideWithValue(mockApi),
      ],
      child: const MaterialApp(home: TicketListScreen()),
    );
  }

  group('TicketListScreen', () {
    testWidgets('shows loading indicator initially', (tester) async {
      final completer = Completer<List<Ticket>>();
      when(
        () => mockApi.listTickets(
          limit: any(named: 'limit'),
          offset: any(named: 'offset'),
        ),
      ).thenAnswer((_) => completer.future);
      await tester.pumpWidget(buildSubject());
      await tester.pump();
      expect(find.byType(CircularProgressIndicator), findsOneWidget);
      // Complete to avoid pending future leak
      completer.complete([]);
    });

    testWidgets('shows empty state when no tickets', (tester) async {
      when(
        () => mockApi.listTickets(
          limit: any(named: 'limit'),
          offset: any(named: 'offset'),
        ),
      ).thenAnswer((_) async => []);
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('No tickets yet'), findsOneWidget);
    });

    testWidgets('displays ticket list with status badges', (tester) async {
      when(
        () => mockApi.listTickets(
          limit: any(named: 'limit'),
          offset: any(named: 'offset'),
        ),
      ).thenAnswer(
        (_) async => [
          const Ticket(
            id: 't1',
            category: 'technical',
            priority: 'high',
            subject: 'App Crash Bug',
            status: 'open',
            createdAt: '2026-01-10T09:00:00Z',
            updatedAt: '2026-01-10T09:00:00Z',
          ),
          const Ticket(
            id: 't2',
            category: 'billing',
            priority: 'medium',
            subject: 'Billing Question',
            status: 'closed',
            createdAt: '2026-01-08T09:00:00Z',
            updatedAt: '2026-01-09T09:00:00Z',
          ),
        ],
      );
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('App Crash Bug'), findsOneWidget);
      expect(find.text('Billing Question'), findsOneWidget);
      expect(find.text('Open'), findsOneWidget);
      expect(find.text('Closed'), findsOneWidget);
    });

    testWidgets('has FAB to create ticket', (tester) async {
      when(
        () => mockApi.listTickets(
          limit: any(named: 'limit'),
          offset: any(named: 'offset'),
        ),
      ).thenAnswer((_) async => []);
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.byType(FloatingActionButton), findsOneWidget);
    });
  });
}
