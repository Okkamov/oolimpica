import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/messaging/data/models/messaging_models.dart';
import 'package:oolimpica/features/messaging/presentation/screens/chat_screen.dart';

void main() {
  group('ChatScreen', () {
    testWidgets('shows loading indicator initially', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            messagesProvider.overrideWith(_LoadingMessagesNotifier.new),
          ],
          child: const MaterialApp(
            home: ChatScreen(conversationId: 'conv1'),
          ),
        ),
      );

      expect(find.byType(CircularProgressIndicator), findsOneWidget);
    });

    testWidgets('shows empty state when no messages', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            messagesProvider.overrideWith(_EmptyMessagesNotifier.new),
          ],
          child: const MaterialApp(
            home: ChatScreen(conversationId: 'conv1'),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('No messages yet'), findsOneWidget);
    });

    testWidgets('renders message bubbles', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            messagesProvider.overrideWith(_MockMessagesNotifier.new),
          ],
          child: const MaterialApp(
            home: ChatScreen(conversationId: 'conv1'),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Hello!'), findsOneWidget);
      expect(find.text('Hi there!'), findsOneWidget);
    });

    testWidgets('has text input and send button', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            messagesProvider.overrideWith(_EmptyMessagesNotifier.new),
          ],
          child: const MaterialApp(
            home: ChatScreen(conversationId: 'conv1'),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byType(TextField), findsOneWidget);
      expect(find.byIcon(Icons.send), findsOneWidget);
    });

    testWidgets('has app bar titled Chat', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            messagesProvider.overrideWith(_EmptyMessagesNotifier.new),
          ],
          child: const MaterialApp(
            home: ChatScreen(conversationId: 'conv1'),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(
        find.descendant(
          of: find.byType(AppBar),
          matching: find.text('Chat'),
        ),
        findsOneWidget,
      );
    });
  });
}

class _LoadingMessagesNotifier extends MessagesNotifier {
  final _completer = Completer<List<Message>>();
  @override
  Future<List<Message>> build(String arg) => _completer.future;
}

class _EmptyMessagesNotifier extends MessagesNotifier {
  @override
  Future<List<Message>> build(String arg) async => [];
}

class _MockMessagesNotifier extends MessagesNotifier {
  @override
  Future<List<Message>> build(String arg) async => [
        const Message(
          id: 'm1',
          conversationId: 'conv1',
          senderId: 'u1',
          content: 'Hello!',
          createdAt: '2026-02-01T12:00:00Z',
          isMine: true,
        ),
        const Message(
          id: 'm2',
          conversationId: 'conv1',
          senderId: 'u2',
          content: 'Hi there!',
          createdAt: '2026-02-01T12:01:00Z',
          isMine: false,
        ),
      ];
}
