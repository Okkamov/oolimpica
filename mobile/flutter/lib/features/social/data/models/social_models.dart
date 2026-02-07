import 'package:freezed_annotation/freezed_annotation.dart';

part 'social_models.freezed.dart';
part 'social_models.g.dart';

@freezed
class Community with _$Community {
  const factory Community({
    required String id,
    required String name,
    required String description,
    @JsonKey(name: 'member_count') @Default(0) int memberCount,
    @JsonKey(name: 'created_at') String? createdAt,
  }) = _Community;

  factory Community.fromJson(Map<String, dynamic> json) =>
      _$CommunityFromJson(json);
}

@freezed
class Group with _$Group {
  const factory Group({
    required String id,
    required String name,
    String? description,
    @JsonKey(name: 'parent_id') String? parentId,
  }) = _Group;

  factory Group.fromJson(Map<String, dynamic> json) => _$GroupFromJson(json);
}

@freezed
class FeedItem with _$FeedItem {
  const factory FeedItem({
    required String id,
    required String type,
    required String content,
    @JsonKey(name: 'author_id') required String authorId,
    @JsonKey(name: 'author_name') required String authorName,
    @JsonKey(name: 'created_at') required String createdAt,
  }) = _FeedItem;

  factory FeedItem.fromJson(Map<String, dynamic> json) =>
      _$FeedItemFromJson(json);
}

@freezed
class ForumThread with _$ForumThread {
  const factory ForumThread({
    required String id,
    @JsonKey(name: 'community_id') required String communityId,
    required String title,
    required String body,
    @JsonKey(name: 'author_id') required String authorId,
    @JsonKey(name: 'post_count') @Default(0) int postCount,
    @JsonKey(name: 'created_at') String? createdAt,
  }) = _ForumThread;

  factory ForumThread.fromJson(Map<String, dynamic> json) =>
      _$ForumThreadFromJson(json);
}

@freezed
class ForumPost with _$ForumPost {
  const factory ForumPost({
    required String id,
    @JsonKey(name: 'thread_id') required String threadId,
    required String body,
    @JsonKey(name: 'author_id') required String authorId,
    @JsonKey(name: 'created_at') String? createdAt,
  }) = _ForumPost;

  factory ForumPost.fromJson(Map<String, dynamic> json) =>
      _$ForumPostFromJson(json);
}
