// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'activity_models.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_$ActivityDefinitionImpl _$$ActivityDefinitionImplFromJson(
        Map<String, dynamic> json) =>
    _$ActivityDefinitionImpl(
      id: json['id'] as String,
      version: (json['version'] as num).toInt(),
      authorId: json['author_id'] as String,
      sportId: json['sport_id'] as String,
      name: json['name'] as String,
      description: json['description'] as String?,
      activityType: json['activity_type'] as String,
      openness: json['openness'] as String,
      locality: json['locality'] as String,
      state: json['state'] as String,
      createdAt: json['created_at'] as String,
      updatedAt: json['updated_at'] as String,
    );

Map<String, dynamic> _$$ActivityDefinitionImplToJson(
        _$ActivityDefinitionImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'version': instance.version,
      'author_id': instance.authorId,
      'sport_id': instance.sportId,
      'name': instance.name,
      'description': instance.description,
      'activity_type': instance.activityType,
      'openness': instance.openness,
      'locality': instance.locality,
      'state': instance.state,
      'created_at': instance.createdAt,
      'updated_at': instance.updatedAt,
    };

_$ActivityInstanceImpl _$$ActivityInstanceImplFromJson(
        Map<String, dynamic> json) =>
    _$ActivityInstanceImpl(
      id: json['id'] as String,
      definitionId: json['definition_id'] as String,
      state: json['state'] as String,
      startedAt: json['started_at'] as String?,
      completedAt: json['completed_at'] as String?,
      createdAt: json['created_at'] as String,
      updatedAt: json['updated_at'] as String,
    );

Map<String, dynamic> _$$ActivityInstanceImplToJson(
        _$ActivityInstanceImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'definition_id': instance.definitionId,
      'state': instance.state,
      'started_at': instance.startedAt,
      'completed_at': instance.completedAt,
      'created_at': instance.createdAt,
      'updated_at': instance.updatedAt,
    };

_$CreateActivityRequestImpl _$$CreateActivityRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$CreateActivityRequestImpl(
      name: json['name'] as String,
      sportId: json['sport_id'] as String,
      description: json['description'] as String?,
      activityType: json['activity_type'] as String,
      openness: json['openness'] as String,
      locality: json['locality'] as String,
    );

Map<String, dynamic> _$$CreateActivityRequestImplToJson(
        _$CreateActivityRequestImpl instance) =>
    <String, dynamic>{
      'name': instance.name,
      'sport_id': instance.sportId,
      'description': instance.description,
      'activity_type': instance.activityType,
      'openness': instance.openness,
      'locality': instance.locality,
    };

_$ActivityFilterImpl _$$ActivityFilterImplFromJson(Map<String, dynamic> json) =>
    _$ActivityFilterImpl(
      sportId: json['sport_id'] as String?,
      activityType: json['activity_type'] as String?,
      state: json['state'] as String?,
      limit: (json['limit'] as num?)?.toInt() ?? 20,
      offset: (json['offset'] as num?)?.toInt() ?? 0,
    );

Map<String, dynamic> _$$ActivityFilterImplToJson(
        _$ActivityFilterImpl instance) =>
    <String, dynamic>{
      'sport_id': instance.sportId,
      'activity_type': instance.activityType,
      'state': instance.state,
      'limit': instance.limit,
      'offset': instance.offset,
    };

_$TransitionRequestImpl _$$TransitionRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$TransitionRequestImpl(
      currentState: json['current_state'] as String,
      targetState: json['target_state'] as String,
    );

Map<String, dynamic> _$$TransitionRequestImplToJson(
        _$TransitionRequestImpl instance) =>
    <String, dynamic>{
      'current_state': instance.currentState,
      'target_state': instance.targetState,
    };
