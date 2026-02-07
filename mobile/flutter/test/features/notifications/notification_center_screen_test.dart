import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/features/notifications/data/api/notification_api.dart';
import 'package:oolimpica/features/notifications/data/models/notification_models.dart';
import 'package:oolimpica/features/notifications/presentation/screens/notification_center_screen.dart';

class MockNotificationApi extends Mock implements NotificationApi {}

void main() {
  late MockNotificationApi mockApi;

  setUp(() {
    mockApi = MockNotificationApi();
  });

  Widget buildSubject() {
    return ProviderScope(
      overrides: [
        notificationApiProvider.overrideWithValue(mockApi),
      ],
      child: const MaterialApp(home: NotificationCenterScreen()),
    );
  }

  group('NotificationCenterScreen', () {
    testWidgets('shows loading indicator initially', (tester) async {
      final completer = Completer<List<AppNotification>>();
      when(
        () => mockApi.listNotifications(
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

    testWidgets('shows empty state when no notifications', (tester) async {
      when(
        () => mockApi.listNotifications(
          limit: any(named: 'limit'),
          offset: any(named: 'offset'),
        ),
      ).thenAnswer((_) async => []);
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('No notifications'), findsOneWidget);
    });

    testWidgets('displays notifications list', (tester) async {
      when(
        () => mockApi.listNotifications(
          limit: any(named: 'limit'),
          offset: any(named: 'offset'),
        ),
      ).thenAnswer(
        (_) async => [
          const AppNotification(
            id: 'n1',
            type: 'message',
            title: 'Test Notification',
            body: 'This is a test body',
            isRead: false,
            createdAt: '2026-01-20T14:30:00Z',
          ),
          const AppNotification(
            id: 'n2',
            type: 'system',
            title: 'Read Notification',
            body: 'Already seen',
            isRead: true,
            createdAt: '2026-01-19T10:00:00Z',
          ),
        ],
      );
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('Test Notification'), findsOneWidget);
      expect(find.text('Read Notification'), findsOneWidget);
    });

    testWidgets('shows Mark all read button', (tester) async {
      when(
        () => mockApi.listNotifications(
          limit: any(named: 'limit'),
          offset: any(named: 'offset'),
        ),
      ).thenAnswer((_) async => []);
      await tester.pumpWidget(buildSubject());
      await tester.pumpAndSettle();
      expect(find.text('Mark all read'), findsOneWidget);
    });
  });
}
