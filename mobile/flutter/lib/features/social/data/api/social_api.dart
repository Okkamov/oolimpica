import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/social/data/models/social_models.dart';

final socialApiProvider = Provider<SocialApi>((ref) {
  return SocialApi(ref.read(apiClientProvider));
});

class SocialApi {
  SocialApi(this._dio);
  final Dio _dio;

  // ── Communities ──────────────────────────────────────────────────────

  Future<Community> createCommunity({
    required String name,
    required String description,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/communities',
        data: {'name': name, 'description': description},
      );
      return Community.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<Community> getCommunity(String id) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/communities/$id',
      );
      return Community.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<void> addMember({
    required String communityId,
    required String userId,
  }) async {
    try {
      await _dio.post<Map<String, dynamic>>(
        '/communities/$communityId/members',
        data: {'user_id': userId},
      );
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<void> removeMember({
    required String communityId,
    required String userId,
  }) async {
    try {
      await _dio.delete<Map<String, dynamic>>(
        '/communities/$communityId/members/$userId',
      );
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  // ── Groups ──────────────────────────────────────────────────────────

  Future<Group> createGroup({
    required String name,
    String? description,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/groups',
        data: {'name': name, if (description != null) 'description': description},
      );
      return Group.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<Group> getGroup(String id) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/groups/$id',
      );
      return Group.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  // ── Feed ────────────────────────────────────────────────────────────

  Future<List<FeedItem>> getFeed({String? cursor, int limit = 20}) async {
    try {
      final response = await _dio.get<List<dynamic>>(
        '/feed',
        queryParameters: {
          'limit': limit,
          if (cursor != null) 'cursor': cursor,
        },
      );
      return response.data!
          .cast<Map<String, dynamic>>()
          .map(FeedItem.fromJson)
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  // ── Forums ──────────────────────────────────────────────────────────

  Future<ForumThread> createThread({
    required String communityId,
    required String title,
    required String body,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/forums/threads',
        data: {
          'community_id': communityId,
          'title': title,
          'body': body,
        },
      );
      return ForumThread.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<ForumThread> getThread(String id) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/forums/threads/$id',
      );
      return ForumThread.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<List<ForumPost>> listPosts(
    String threadId, {
    int limit = 20,
    int offset = 0,
  }) async {
    try {
      final response = await _dio.get<List<dynamic>>(
        '/forums/threads/$threadId/posts',
        queryParameters: {'limit': limit, 'offset': offset},
      );
      return response.data!
          .cast<Map<String, dynamic>>()
          .map(ForumPost.fromJson)
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<ForumPost> createPost({
    required String threadId,
    required String body,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/forums/threads/$threadId/posts',
        data: {'body': body},
      );
      return ForumPost.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }
}
