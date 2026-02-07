import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/messaging/data/models/messaging_models.dart';
import 'package:oolimpica/features/messaging/presentation/screens/conversation_list_screen.dart';

void main() {
  group('ConversationListScreen', () {
    testWidgets('shows loading indicator initially', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            conversationsProvider
                .overrideWith(_LoadingConversationsNotifier.new),
          ],
          child: const MaterialApp(home: ConversationListScreen()),
        ),
      );

      expect(find.byType(CircularProgressIndicator), findsOneWidget);
    });

    testWidgets('shows empty state when no conversations', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            conversationsProvider
                .overrideWith(_EmptyConversationsNotifier.new),
          ],
          child: const MaterialApp(home: ConversationListScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('No conversations yet'), findsOneWidget);
    });

    testWidgets('renders conversation tiles', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            conversationsProvider
                .overrideWith(_MockConversationsNotifier.new),
          ],
          child: const MaterialApp(home: ConversationListScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Alice'), findsOneWidget);
      expect(find.text('Hey!'), findsOneWidget);
      expect(find.text('Team Chat'), findsOneWidget);
    });

    testWidgets('shows unread badge', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            conversationsProvider
                .overrideWith(_MockConversationsNotifier.new),
          ],
          child: const MaterialApp(home: ConversationListScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('3'), findsOneWidget);
    });

    testWidgets('has app bar titled Messages', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            conversationsProvider
                .overrideWith(_EmptyConversationsNotifier.new),
          ],
          child: const MaterialApp(home: ConversationListScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(
        find.descendant(
          of: find.byType(AppBar),
          matching: find.text('Messages'),
        ),
        findsOneWidget,
      );
    });

    testWidgets('has floating action button', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            conversationsProvider
                .overrideWith(_EmptyConversationsNotifier.new),
          ],
          child: const MaterialApp(home: ConversationListScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byType(FloatingActionButton), findsOneWidget);
    });
  });
}

class _LoadingConversationsNotifier extends ConversationsNotifier {
  final _completer = Completer<List<Conversation>>();
  @override
  Future<List<Conversation>> build() => _completer.future;
}

class _EmptyConversationsNotifier extends ConversationsNotifier {
  @override
  Future<List<Conversation>> build() async => [];
}

class _MockConversationsNotifier extends ConversationsNotifier {
  @override
  Future<List<Conversation>> build() async => [
        const Conversation(
          id: 'conv1',
          type: 'dm',
          name: 'Alice',
          lastMessage: 'Hey!',
          lastMessageAt: '2026-02-01T12:00:00Z',
          unreadCount: 3,
        ),
        const Conversation(
          id: 'conv2',
          type: 'group',
          name: 'Team Chat',
          lastMessage: 'Meeting at 5',
          lastMessageAt: '2026-02-01T11:00:00Z',
          unreadCount: 0,
        ),
      ];
}
