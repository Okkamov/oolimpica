import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/messaging/data/api/messaging_api.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late MessagingApi api;

  setUp(() {
    mockDio = MockDio();
    api = MessagingApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  group('MessagingApi', () {
    test('createDm returns Conversation', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/messaging/conversations/dm',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {'id': 'conv1', 'type': 'dm', 'name': 'Alice'},
          statusCode: 201,
          requestOptions:
              RequestOptions(path: '/messaging/conversations/dm'),
        ),
      );

      final result = await api.createDm(userId: 'u1');
      expect(result.id, 'conv1');
      expect(result.type, 'dm');
    });

    test('createGroupChat returns Conversation', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/messaging/conversations/group',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {'id': 'conv2', 'type': 'group', 'name': 'Team'},
          statusCode: 201,
          requestOptions:
              RequestOptions(path: '/messaging/conversations/group'),
        ),
      );

      final result = await api.createGroupChat(
        name: 'Team',
        userIds: ['u1', 'u2'],
      );
      expect(result.id, 'conv2');
      expect(result.type, 'group');
    });

    test('listConversations returns list', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/messaging/conversations',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [
            {'id': 'conv1', 'type': 'dm', 'name': 'Alice'},
            {'id': 'conv2', 'type': 'group', 'name': 'Team'},
          ],
          statusCode: 200,
          requestOptions:
              RequestOptions(path: '/messaging/conversations'),
        ),
      );

      final result = await api.listConversations();
      expect(result, hasLength(2));
      expect(result[0].id, 'conv1');
      expect(result[1].id, 'conv2');
    });

    test('sendMessage returns Message', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/messaging/conversations/conv1/messages',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'm1',
            'conversation_id': 'conv1',
            'sender_id': 'u1',
            'content': 'Hello',
            'created_at': '2026-02-01T12:00:00Z',
            'is_mine': true,
          },
          statusCode: 201,
          requestOptions: RequestOptions(
            path: '/messaging/conversations/conv1/messages',
          ),
        ),
      );

      final result = await api.sendMessage(
        conversationId: 'conv1',
        content: 'Hello',
      );
      expect(result.id, 'm1');
      expect(result.content, 'Hello');
      expect(result.isMine, true);
    });

    test('listMessages returns list', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/messaging/conversations/conv1/messages',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [
            {
              'id': 'm1',
              'conversation_id': 'conv1',
              'sender_id': 'u1',
              'content': 'Hello',
              'created_at': '2026-02-01T12:00:00Z',
              'is_mine': true,
            },
            {
              'id': 'm2',
              'conversation_id': 'conv1',
              'sender_id': 'u2',
              'content': 'Hi',
              'created_at': '2026-02-01T12:01:00Z',
              'is_mine': false,
            },
          ],
          statusCode: 200,
          requestOptions: RequestOptions(
            path: '/messaging/conversations/conv1/messages',
          ),
        ),
      );

      final result = await api.listMessages('conv1');
      expect(result, hasLength(2));
      expect(result[0].isMine, true);
      expect(result[1].isMine, false);
    });

    test('sendMessage throws ApiException on error', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/messaging/conversations/conv1/messages',
          data: any(named: 'data'),
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Forbidden'},
            statusCode: 403,
            requestOptions: RequestOptions(
              path: '/messaging/conversations/conv1/messages',
            ),
          ),
          requestOptions: RequestOptions(
            path: '/messaging/conversations/conv1/messages',
          ),
        ),
      );

      expect(
        () => api.sendMessage(conversationId: 'conv1', content: 'Hi'),
        throwsA(isA<ApiException>()),
      );
    });
  });
}
