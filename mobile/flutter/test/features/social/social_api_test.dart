import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/social/data/api/social_api.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late SocialApi api;

  setUp(() {
    mockDio = MockDio();
    api = SocialApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  group('SocialApi — Communities', () {
    test('createCommunity returns Community', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/communities',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'c1',
            'name': 'Runners',
            'description': 'Run club',
            'member_count': 1,
          },
          statusCode: 201,
          requestOptions: RequestOptions(path: '/communities'),
        ),
      );

      final result = await api.createCommunity(
        name: 'Runners',
        description: 'Run club',
      );
      expect(result.id, 'c1');
      expect(result.name, 'Runners');
    });

    test('getCommunity returns Community', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/communities/c1'),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'c1',
            'name': 'Runners',
            'description': 'Run club',
            'member_count': 10,
          },
          statusCode: 200,
          requestOptions: RequestOptions(path: '/communities/c1'),
        ),
      );

      final result = await api.getCommunity('c1');
      expect(result.id, 'c1');
      expect(result.memberCount, 10);
    });

    test('addMember completes', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/communities/c1/members',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: <String, dynamic>{},
          statusCode: 200,
          requestOptions: RequestOptions(path: '/communities/c1/members'),
        ),
      );

      await expectLater(
        api.addMember(communityId: 'c1', userId: 'u1'),
        completes,
      );
    });

    test('removeMember completes', () async {
      when(
        () => mockDio.delete<Map<String, dynamic>>(
          '/communities/c1/members/u1',
        ),
      ).thenAnswer(
        (_) async => Response(
          data: <String, dynamic>{},
          statusCode: 204,
          requestOptions:
              RequestOptions(path: '/communities/c1/members/u1'),
        ),
      );

      await expectLater(
        api.removeMember(communityId: 'c1', userId: 'u1'),
        completes,
      );
    });

    test('getCommunity throws ApiException on 404', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/communities/bad'),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Not found'},
            statusCode: 404,
            requestOptions: RequestOptions(path: '/communities/bad'),
          ),
          requestOptions: RequestOptions(path: '/communities/bad'),
        ),
      );

      expect(
        () => api.getCommunity('bad'),
        throwsA(isA<ApiException>()),
      );
    });
  });

  group('SocialApi — Groups', () {
    test('createGroup returns Group', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/groups',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {'id': 'g1', 'name': 'Team A'},
          statusCode: 201,
          requestOptions: RequestOptions(path: '/groups'),
        ),
      );

      final result = await api.createGroup(name: 'Team A');
      expect(result.id, 'g1');
      expect(result.name, 'Team A');
    });

    test('getGroup returns Group', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/groups/g1'),
      ).thenAnswer(
        (_) async => Response(
          data: {'id': 'g1', 'name': 'Team A', 'parent_id': 'g0'},
          statusCode: 200,
          requestOptions: RequestOptions(path: '/groups/g1'),
        ),
      );

      final result = await api.getGroup('g1');
      expect(result.parentId, 'g0');
    });
  });

  group('SocialApi — Feed', () {
    test('getFeed returns list of FeedItems', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/feed',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [
            {
              'id': 'f1',
              'type': 'post',
              'content': 'Hello',
              'author_id': 'u1',
              'author_name': 'Alice',
              'created_at': '2026-01-01T00:00:00Z',
            },
          ],
          statusCode: 200,
          requestOptions: RequestOptions(path: '/feed'),
        ),
      );

      final items = await api.getFeed();
      expect(items, hasLength(1));
      expect(items.first.id, 'f1');
    });
  });

  group('SocialApi — Forums', () {
    test('createThread returns ForumThread', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/forums/threads',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 't1',
            'community_id': 'c1',
            'title': 'Best routes',
            'body': 'Share your faves',
            'author_id': 'u1',
            'post_count': 0,
          },
          statusCode: 201,
          requestOptions: RequestOptions(path: '/forums/threads'),
        ),
      );

      final result = await api.createThread(
        communityId: 'c1',
        title: 'Best routes',
        body: 'Share your faves',
      );
      expect(result.id, 't1');
      expect(result.title, 'Best routes');
    });

    test('getThread returns ForumThread', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/forums/threads/t1'),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 't1',
            'community_id': 'c1',
            'title': 'Best routes',
            'body': 'Share',
            'author_id': 'u1',
            'post_count': 3,
          },
          statusCode: 200,
          requestOptions: RequestOptions(path: '/forums/threads/t1'),
        ),
      );

      final result = await api.getThread('t1');
      expect(result.postCount, 3);
    });

    test('listPosts returns list of ForumPost', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/forums/threads/t1/posts',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [
            {
              'id': 'p1',
              'thread_id': 't1',
              'body': 'Nice!',
              'author_id': 'u2',
              'created_at': '2026-02-01T00:00:00Z',
            },
          ],
          statusCode: 200,
          requestOptions: RequestOptions(path: '/forums/threads/t1/posts'),
        ),
      );

      final posts = await api.listPosts('t1');
      expect(posts, hasLength(1));
      expect(posts.first.body, 'Nice!');
    });

    test('createPost returns ForumPost', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/forums/threads/t1/posts',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'p2',
            'thread_id': 't1',
            'body': 'Reply',
            'author_id': 'u1',
            'created_at': '2026-02-01T01:00:00Z',
          },
          statusCode: 201,
          requestOptions: RequestOptions(path: '/forums/threads/t1/posts'),
        ),
      );

      final post = await api.createPost(threadId: 't1', body: 'Reply');
      expect(post.id, 'p2');
      expect(post.body, 'Reply');
    });
  });
}
