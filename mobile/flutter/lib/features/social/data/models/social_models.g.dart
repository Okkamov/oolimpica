// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'social_models.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_$CommunityImpl _$$CommunityImplFromJson(Map<String, dynamic> json) =>
    _$CommunityImpl(
      id: json['id'] as String,
      name: json['name'] as String,
      description: json['description'] as String,
      memberCount: (json['member_count'] as num?)?.toInt() ?? 0,
      createdAt: json['created_at'] as String?,
    );

Map<String, dynamic> _$$CommunityImplToJson(_$CommunityImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'name': instance.name,
      'description': instance.description,
      'member_count': instance.memberCount,
      'created_at': instance.createdAt,
    };

_$GroupImpl _$$GroupImplFromJson(Map<String, dynamic> json) => _$GroupImpl(
      id: json['id'] as String,
      name: json['name'] as String,
      description: json['description'] as String?,
      parentId: json['parent_id'] as String?,
    );

Map<String, dynamic> _$$GroupImplToJson(_$GroupImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'name': instance.name,
      'description': instance.description,
      'parent_id': instance.parentId,
    };

_$FeedItemImpl _$$FeedItemImplFromJson(Map<String, dynamic> json) =>
    _$FeedItemImpl(
      id: json['id'] as String,
      type: json['type'] as String,
      content: json['content'] as String,
      authorId: json['author_id'] as String,
      authorName: json['author_name'] as String,
      createdAt: json['created_at'] as String,
    );

Map<String, dynamic> _$$FeedItemImplToJson(_$FeedItemImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'type': instance.type,
      'content': instance.content,
      'author_id': instance.authorId,
      'author_name': instance.authorName,
      'created_at': instance.createdAt,
    };

_$ForumThreadImpl _$$ForumThreadImplFromJson(Map<String, dynamic> json) =>
    _$ForumThreadImpl(
      id: json['id'] as String,
      communityId: json['community_id'] as String,
      title: json['title'] as String,
      body: json['body'] as String,
      authorId: json['author_id'] as String,
      postCount: (json['post_count'] as num?)?.toInt() ?? 0,
      createdAt: json['created_at'] as String?,
    );

Map<String, dynamic> _$$ForumThreadImplToJson(_$ForumThreadImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'community_id': instance.communityId,
      'title': instance.title,
      'body': instance.body,
      'author_id': instance.authorId,
      'post_count': instance.postCount,
      'created_at': instance.createdAt,
    };

_$ForumPostImpl _$$ForumPostImplFromJson(Map<String, dynamic> json) =>
    _$ForumPostImpl(
      id: json['id'] as String,
      threadId: json['thread_id'] as String,
      body: json['body'] as String,
      authorId: json['author_id'] as String,
      createdAt: json['created_at'] as String?,
    );

Map<String, dynamic> _$$ForumPostImplToJson(_$ForumPostImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'thread_id': instance.threadId,
      'body': instance.body,
      'author_id': instance.authorId,
      'created_at': instance.createdAt,
    };
