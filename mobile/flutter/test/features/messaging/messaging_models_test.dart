import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/messaging/data/models/messaging_models.dart';

void main() {
  group('Conversation', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 'conv1',
        'type': 'dm',
        'name': 'Alice',
        'last_message': 'Hey!',
        'last_message_at': '2026-02-01T12:00:00Z',
        'unread_count': 3,
      };
      final convo = Conversation.fromJson(json);
      expect(convo.id, 'conv1');
      expect(convo.type, 'dm');
      expect(convo.name, 'Alice');
      expect(convo.lastMessage, 'Hey!');
      expect(convo.lastMessageAt, '2026-02-01T12:00:00Z');
      expect(convo.unreadCount, 3);

      final restored = Conversation.fromJson(convo.toJson());
      expect(restored, convo);
    });

    test('unreadCount defaults to 0', () {
      final json = {'id': 'conv2', 'type': 'group'};
      final convo = Conversation.fromJson(json);
      expect(convo.unreadCount, 0);
    });

    test('optional fields can be null', () {
      final json = {'id': 'conv3', 'type': 'dm'};
      final convo = Conversation.fromJson(json);
      expect(convo.name, isNull);
      expect(convo.lastMessage, isNull);
      expect(convo.lastMessageAt, isNull);
    });
  });

  group('Message', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 'm1',
        'conversation_id': 'conv1',
        'sender_id': 'u1',
        'content': 'Hello!',
        'created_at': '2026-02-01T12:00:00Z',
        'is_mine': true,
      };
      final message = Message.fromJson(json);
      expect(message.id, 'm1');
      expect(message.conversationId, 'conv1');
      expect(message.senderId, 'u1');
      expect(message.content, 'Hello!');
      expect(message.isMine, true);

      final restored = Message.fromJson(message.toJson());
      expect(restored, message);
    });

    test('isMine defaults to false', () {
      final json = {
        'id': 'm2',
        'conversation_id': 'conv1',
        'sender_id': 'u2',
        'content': 'Hi',
        'created_at': '2026-02-01T12:01:00Z',
      };
      final message = Message.fromJson(json);
      expect(message.isMine, false);
    });
  });

  group('CreateDmRequest', () {
    test('fromJson and toJson roundtrip', () {
      const request = CreateDmRequest(userId: 'u1');
      final json = request.toJson();
      final restored = CreateDmRequest.fromJson(json);
      expect(restored.userId, 'u1');
      expect(json['user_id'], 'u1');
    });
  });

  group('CreateGroupChatRequest', () {
    test('fromJson and toJson roundtrip', () {
      const request = CreateGroupChatRequest(
        name: 'Team Chat',
        userIds: ['u1', 'u2', 'u3'],
      );
      final json = request.toJson();
      final restored = CreateGroupChatRequest.fromJson(json);
      expect(restored.name, 'Team Chat');
      expect(restored.userIds, ['u1', 'u2', 'u3']);
      expect(json['user_ids'], ['u1', 'u2', 'u3']);
    });
  });

  group('SendMessageRequest', () {
    test('fromJson and toJson roundtrip', () {
      const request = SendMessageRequest(content: 'Hey there');
      final json = request.toJson();
      final restored = SendMessageRequest.fromJson(json);
      expect(restored.content, 'Hey there');
    });
  });
}
