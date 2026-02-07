// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'messaging_models.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_$ConversationImpl _$$ConversationImplFromJson(Map<String, dynamic> json) =>
    _$ConversationImpl(
      id: json['id'] as String,
      type: json['type'] as String,
      name: json['name'] as String?,
      lastMessage: json['last_message'] as String?,
      lastMessageAt: json['last_message_at'] as String?,
      unreadCount: (json['unread_count'] as num?)?.toInt() ?? 0,
    );

Map<String, dynamic> _$$ConversationImplToJson(_$ConversationImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'type': instance.type,
      'name': instance.name,
      'last_message': instance.lastMessage,
      'last_message_at': instance.lastMessageAt,
      'unread_count': instance.unreadCount,
    };

_$MessageImpl _$$MessageImplFromJson(Map<String, dynamic> json) =>
    _$MessageImpl(
      id: json['id'] as String,
      conversationId: json['conversation_id'] as String,
      senderId: json['sender_id'] as String,
      content: json['content'] as String,
      createdAt: json['created_at'] as String,
      isMine: json['is_mine'] as bool? ?? false,
    );

Map<String, dynamic> _$$MessageImplToJson(_$MessageImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'conversation_id': instance.conversationId,
      'sender_id': instance.senderId,
      'content': instance.content,
      'created_at': instance.createdAt,
      'is_mine': instance.isMine,
    };

_$CreateDmRequestImpl _$$CreateDmRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$CreateDmRequestImpl(
      userId: json['user_id'] as String,
    );

Map<String, dynamic> _$$CreateDmRequestImplToJson(
        _$CreateDmRequestImpl instance) =>
    <String, dynamic>{
      'user_id': instance.userId,
    };

_$CreateGroupChatRequestImpl _$$CreateGroupChatRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$CreateGroupChatRequestImpl(
      name: json['name'] as String,
      userIds:
          (json['user_ids'] as List<dynamic>).map((e) => e as String).toList(),
    );

Map<String, dynamic> _$$CreateGroupChatRequestImplToJson(
        _$CreateGroupChatRequestImpl instance) =>
    <String, dynamic>{
      'name': instance.name,
      'user_ids': instance.userIds,
    };

_$SendMessageRequestImpl _$$SendMessageRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$SendMessageRequestImpl(
      content: json['content'] as String,
    );

Map<String, dynamic> _$$SendMessageRequestImplToJson(
        _$SendMessageRequestImpl instance) =>
    <String, dynamic>{
      'content': instance.content,
    };
