import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/social/data/models/social_models.dart';
import 'package:oolimpica/features/social/presentation/screens/feed_screen.dart';

void main() {
  group('FeedScreen', () {
    testWidgets('shows loading indicator initially', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            feedProvider.overrideWith(_LoadingFeedNotifier.new),
          ],
          child: const MaterialApp(home: FeedScreen()),
        ),
      );

      expect(find.byType(CircularProgressIndicator), findsOneWidget);
    });

    testWidgets('shows empty state when no items', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            feedProvider.overrideWith(_EmptyFeedNotifier.new),
          ],
          child: const MaterialApp(home: FeedScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('No feed items yet'), findsOneWidget);
    });

    testWidgets('renders feed cards when data loaded', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            feedProvider.overrideWith(_MockFeedNotifier.new),
          ],
          child: const MaterialApp(home: FeedScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Alice'), findsOneWidget);
      expect(find.text('Hello world'), findsOneWidget);
      expect(find.text('Bob'), findsOneWidget);
    });

    testWidgets('shows error state with retry', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            feedProvider.overrideWith(_ErrorFeedNotifier.new),
          ],
          child: const MaterialApp(home: FeedScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Retry'), findsOneWidget);
    });

    testWidgets('has app bar titled Feed', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            feedProvider.overrideWith(_EmptyFeedNotifier.new),
          ],
          child: const MaterialApp(home: FeedScreen()),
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
  });
}

class _LoadingFeedNotifier extends FeedNotifier {
  final _completer = Completer<List<FeedItem>>();
  @override
  Future<List<FeedItem>> build() => _completer.future;
}

class _EmptyFeedNotifier extends FeedNotifier {
  @override
  Future<List<FeedItem>> build() async => [];
}

class _MockFeedNotifier extends FeedNotifier {
  @override
  Future<List<FeedItem>> build() async => [
        const FeedItem(
          id: 'f1',
          type: 'post',
          content: 'Hello world',
          authorId: 'u1',
          authorName: 'Alice',
          createdAt: '2026-01-01T00:00:00Z',
        ),
        const FeedItem(
          id: 'f2',
          type: 'activity',
          content: 'Ran 5k',
          authorId: 'u2',
          authorName: 'Bob',
          createdAt: '2026-01-02T00:00:00Z',
        ),
      ];
}

class _ErrorFeedNotifier extends FeedNotifier {
  @override
  Future<List<FeedItem>> build() async {
    throw Exception('Network error');
  }
}
