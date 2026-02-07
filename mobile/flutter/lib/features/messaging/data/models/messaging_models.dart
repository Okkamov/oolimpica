import 'package:freezed_annotation/freezed_annotation.dart';

part 'messaging_models.freezed.dart';
part 'messaging_models.g.dart';

@freezed
class Conversation with _$Conversation {
  const factory Conversation({
    required String id,
    required String type,
    String? name,
    @JsonKey(name: 'last_message') String? lastMessage,
    @JsonKey(name: 'last_message_at') String? lastMessageAt,
    @JsonKey(name: 'unread_count') @Default(0) int unreadCount,
  }) = _Conversation;

  factory Conversation.fromJson(Map<String, dynamic> json) =>
      _$ConversationFromJson(json);
}

@freezed
class Message with _$Message {
  const factory Message({
    required String id,
    @JsonKey(name: 'conversation_id') required String conversationId,
    @JsonKey(name: 'sender_id') required String senderId,
    required String content,
    @JsonKey(name: 'created_at') required String createdAt,
    @JsonKey(name: 'is_mine') @Default(false) bool isMine,
  }) = _Message;

  factory Message.fromJson(Map<String, dynamic> json) =>
      _$MessageFromJson(json);
}

@freezed
class CreateDmRequest with _$CreateDmRequest {
  const factory CreateDmRequest({
    @JsonKey(name: 'user_id') required String userId,
  }) = _CreateDmRequest;

  factory CreateDmRequest.fromJson(Map<String, dynamic> json) =>
      _$CreateDmRequestFromJson(json);
}

@freezed
class CreateGroupChatRequest with _$CreateGroupChatRequest {
  const factory CreateGroupChatRequest({
    required String name,
    @JsonKey(name: 'user_ids') required List<String> userIds,
  }) = _CreateGroupChatRequest;

  factory CreateGroupChatRequest.fromJson(Map<String, dynamic> json) =>
      _$CreateGroupChatRequestFromJson(json);
}

@freezed
class SendMessageRequest with _$SendMessageRequest {
  const factory SendMessageRequest({
    required String content,
  }) = _SendMessageRequest;

  factory SendMessageRequest.fromJson(Map<String, dynamic> json) =>
      _$SendMessageRequestFromJson(json);
}
