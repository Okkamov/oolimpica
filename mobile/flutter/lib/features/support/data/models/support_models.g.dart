// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'support_models.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_$TicketImpl _$$TicketImplFromJson(Map<String, dynamic> json) => _$TicketImpl(
      id: json['id'] as String,
      category: json['category'] as String,
      priority: json['priority'] as String,
      subject: json['subject'] as String,
      status: json['status'] as String,
      createdAt: json['created_at'] as String,
      updatedAt: json['updated_at'] as String,
    );

Map<String, dynamic> _$$TicketImplToJson(_$TicketImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'category': instance.category,
      'priority': instance.priority,
      'subject': instance.subject,
      'status': instance.status,
      'created_at': instance.createdAt,
      'updated_at': instance.updatedAt,
    };

_$TicketMessageImpl _$$TicketMessageImplFromJson(Map<String, dynamic> json) =>
    _$TicketMessageImpl(
      id: json['id'] as String,
      ticketId: json['ticket_id'] as String,
      body: json['body'] as String,
      authorId: json['author_id'] as String,
      createdAt: json['created_at'] as String,
    );

Map<String, dynamic> _$$TicketMessageImplToJson(_$TicketMessageImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'ticket_id': instance.ticketId,
      'body': instance.body,
      'author_id': instance.authorId,
      'created_at': instance.createdAt,
    };

_$CreateTicketRequestImpl _$$CreateTicketRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$CreateTicketRequestImpl(
      category: json['category'] as String,
      priority: json['priority'] as String,
      subject: json['subject'] as String,
      body: json['body'] as String,
    );

Map<String, dynamic> _$$CreateTicketRequestImplToJson(
        _$CreateTicketRequestImpl instance) =>
    <String, dynamic>{
      'category': instance.category,
      'priority': instance.priority,
      'subject': instance.subject,
      'body': instance.body,
    };

_$ReportRequestImpl _$$ReportRequestImplFromJson(Map<String, dynamic> json) =>
    _$ReportRequestImpl(
      contentType: json['content_type'] as String,
      contentId: json['content_id'] as String,
      reason: json['reason'] as String,
      description: json['description'] as String?,
    );

Map<String, dynamic> _$$ReportRequestImplToJson(_$ReportRequestImpl instance) =>
    <String, dynamic>{
      'content_type': instance.contentType,
      'content_id': instance.contentId,
      'reason': instance.reason,
      'description': instance.description,
    };
