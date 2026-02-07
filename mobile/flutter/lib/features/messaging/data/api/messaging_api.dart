import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/messaging/data/models/messaging_models.dart';

final messagingApiProvider = Provider<MessagingApi>((ref) {
  return MessagingApi(ref.read(apiClientProvider));
});

class MessagingApi {
  MessagingApi(this._dio);
  final Dio _dio;

  Future<Conversation> createDm({required String userId}) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/messaging/conversations/dm',
        data: {'user_id': userId},
      );
      return Conversation.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<Conversation> createGroupChat({
    required String name,
    required List<String> userIds,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/messaging/conversations/group',
        data: {'name': name, 'user_ids': userIds},
      );
      return Conversation.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<List<Conversation>> listConversations({int limit = 50}) async {
    try {
      final response = await _dio.get<List<dynamic>>(
        '/messaging/conversations',
        queryParameters: {'limit': limit},
      );
      return response.data!
          .cast<Map<String, dynamic>>()
          .map(Conversation.fromJson)
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<Message> sendMessage({
    required String conversationId,
    required String content,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/messaging/conversations/$conversationId/messages',
        data: {'content': content},
      );
      return Message.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<List<Message>> listMessages(
    String conversationId, {
    String? cursor,
    int limit = 50,
  }) async {
    try {
      final response = await _dio.get<List<dynamic>>(
        '/messaging/conversations/$conversationId/messages',
        queryParameters: {
          'limit': limit,
          if (cursor != null) 'cursor': cursor,
        },
      );
      return response.data!
          .cast<Map<String, dynamic>>()
          .map(Message.fromJson)
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }
}
