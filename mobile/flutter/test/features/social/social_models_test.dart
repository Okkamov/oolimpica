import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/social/data/models/social_models.dart';

void main() {
  group('Community', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 'c1',
        'name': 'Runners Club',
        'description': 'A community for runners',
        'member_count': 42,
        'created_at': '2026-01-15T10:00:00Z',
      };
      final community = Community.fromJson(json);
      expect(community.id, 'c1');
      expect(community.name, 'Runners Club');
      expect(community.description, 'A community for runners');
      expect(community.memberCount, 42);
      expect(community.createdAt, '2026-01-15T10:00:00Z');

      final restored = Community.fromJson(community.toJson());
      expect(restored, community);
    });

    test('memberCount defaults to 0', () {
      final json = {
        'id': 'c2',
        'name': 'Test',
        'description': 'Desc',
      };
      final community = Community.fromJson(json);
      expect(community.memberCount, 0);
    });
  });

  group('Group', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 'g1',
        'name': 'Team Alpha',
        'description': 'Top team',
        'parent_id': 'g0',
      };
      final group = Group.fromJson(json);
      expect(group.id, 'g1');
      expect(group.name, 'Team Alpha');
      expect(group.description, 'Top team');
      expect(group.parentId, 'g0');

      final restored = Group.fromJson(group.toJson());
      expect(restored, group);
    });

    test('optional fields can be null', () {
      final json = {'id': 'g2', 'name': 'Solo'};
      final group = Group.fromJson(json);
      expect(group.description, isNull);
      expect(group.parentId, isNull);
    });
  });

  group('FeedItem', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 'f1',
        'type': 'post',
        'content': 'Hello world',
        'author_id': 'u1',
        'author_name': 'Alice',
        'created_at': '2026-01-20T12:00:00Z',
      };
      final item = FeedItem.fromJson(json);
      expect(item.id, 'f1');
      expect(item.type, 'post');
      expect(item.content, 'Hello world');
      expect(item.authorId, 'u1');
      expect(item.authorName, 'Alice');

      final restored = FeedItem.fromJson(item.toJson());
      expect(restored, item);
    });
  });

  group('ForumThread', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 't1',
        'community_id': 'c1',
        'title': 'Best routes',
        'body': 'Share your favorite routes',
        'author_id': 'u1',
        'post_count': 5,
        'created_at': '2026-02-01T08:00:00Z',
      };
      final thread = ForumThread.fromJson(json);
      expect(thread.id, 't1');
      expect(thread.communityId, 'c1');
      expect(thread.title, 'Best routes');
      expect(thread.body, 'Share your favorite routes');
      expect(thread.authorId, 'u1');
      expect(thread.postCount, 5);

      final restored = ForumThread.fromJson(thread.toJson());
      expect(restored, thread);
    });

    test('postCount defaults to 0', () {
      final json = {
        'id': 't2',
        'community_id': 'c1',
        'title': 'New',
        'body': 'Body',
        'author_id': 'u2',
      };
      final thread = ForumThread.fromJson(json);
      expect(thread.postCount, 0);
    });
  });

  group('ForumPost', () {
    test('fromJson and toJson roundtrip', () {
      final json = {
        'id': 'p1',
        'thread_id': 't1',
        'body': 'Great thread!',
        'author_id': 'u2',
        'created_at': '2026-02-01T09:00:00Z',
      };
      final post = ForumPost.fromJson(json);
      expect(post.id, 'p1');
      expect(post.threadId, 't1');
      expect(post.body, 'Great thread!');
      expect(post.authorId, 'u2');

      final restored = ForumPost.fromJson(post.toJson());
      expect(restored, post);
    });
  });
}
