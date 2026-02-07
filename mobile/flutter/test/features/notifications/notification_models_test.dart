import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/notifications/data/models/notification_models.dart';

void main() {
  group('AppNotification', () {
    test('toJson and fromJson roundtrip', () {
      const notification = AppNotification(
        id: 'n1',
        type: 'message',
        title: 'New Message',
        body: 'You have a new message from John',
        isRead: false,
        data: {'sender_id': 'u2'},
        createdAt: '2026-01-20T14:30:00Z',
      );
      final json = notification.toJson();
      expect(json['is_read'], false);
      expect(json['created_at'], '2026-01-20T14:30:00Z');

      final restored = AppNotification.fromJson(json);
      expect(restored.id, 'n1');
      expect(restored.type, 'message');
      expect(restored.title, 'New Message');
      expect(restored.body, 'You have a new message from John');
      expect(restored.isRead, false);
      expect(restored.data, {'sender_id': 'u2'});
    });

    test('fromJson handles null data', () {
      final json = {
        'id': 'n2',
        'type': 'system',
        'title': 'System Update',
        'body': 'App updated to v2.0',
        'is_read': true,
        'data': null,
        'created_at': '2026-02-01T08:00:00Z',
      };
      final notification = AppNotification.fromJson(json);
      expect(notification.data, isNull);
      expect(notification.isRead, true);
    });

    test('fromJson parses read notification', () {
      final json = {
        'id': 'n3',
        'type': 'activity',
        'title': 'Activity Started',
        'body': 'Your activity has begun',
        'is_read': true,
        'created_at': '2026-02-05T16:00:00Z',
      };
      final notification = AppNotification.fromJson(json);
      expect(notification.isRead, true);
      expect(notification.type, 'activity');
    });
  });
}
