import 'package:freezed_annotation/freezed_annotation.dart';

part 'activity_models.freezed.dart';
part 'activity_models.g.dart';

@freezed
class ActivityDefinition with _$ActivityDefinition {
  const factory ActivityDefinition({
    required String id,
    required int version,
    @JsonKey(name: 'author_id') required String authorId,
    @JsonKey(name: 'sport_id') required String sportId,
    @JsonKey(name: 'route_id') String? routeId,
    required String name,
    String? description,
    @JsonKey(name: 'activity_type') required String activityType,
    required String openness,
    required String locality,
    required String state,
    @JsonKey(name: 'created_at') required String createdAt,
    @JsonKey(name: 'updated_at') required String updatedAt,
  }) = _ActivityDefinition;

  factory ActivityDefinition.fromJson(Map<String, dynamic> json) =>
      _$ActivityDefinitionFromJson(json);
}

@freezed
class ActivityInstance with _$ActivityInstance {
  const factory ActivityInstance({
    required String id,
    @JsonKey(name: 'definition_id') required String definitionId,
    required String state,
    @JsonKey(name: 'started_at') String? startedAt,
    @JsonKey(name: 'completed_at') String? completedAt,
    @JsonKey(name: 'created_at') required String createdAt,
    @JsonKey(name: 'updated_at') required String updatedAt,
  }) = _ActivityInstance;

  factory ActivityInstance.fromJson(Map<String, dynamic> json) =>
      _$ActivityInstanceFromJson(json);
}

@freezed
class CreateActivityRequest with _$CreateActivityRequest {
  const factory CreateActivityRequest({
    required String name,
    @JsonKey(name: 'sport_id') required String sportId,
    @JsonKey(name: 'route_id') String? routeId,
    String? description,
    @JsonKey(name: 'activity_type') required String activityType,
    required String openness,
    required String locality,
    @JsonKey(name: 'time_constraint') Map<String, dynamic>? timeConstraint,
    List<Map<String, dynamic>>? roles,
    Map<String, dynamic>? scoring,
    @JsonKey(name: 'additional_settings') Map<String, dynamic>? additionalSettings,
    @JsonKey(name: 'parent_id') String? parentId,
  }) = _CreateActivityRequest;

  factory CreateActivityRequest.fromJson(Map<String, dynamic> json) =>
      _$CreateActivityRequestFromJson(json);
}

@freezed
class ActivityFilter with _$ActivityFilter {
  const factory ActivityFilter({
    @JsonKey(name: 'sport_id') String? sportId,
    @JsonKey(name: 'activity_type') String? activityType,
    String? state,
    @Default(20) int limit,
    @Default(0) int offset,
  }) = _ActivityFilter;

  factory ActivityFilter.fromJson(Map<String, dynamic> json) =>
      _$ActivityFilterFromJson(json);
}

@freezed
class TransitionRequest with _$TransitionRequest {
  const factory TransitionRequest({
    @JsonKey(name: 'current_state') required String currentState,
    @JsonKey(name: 'target_state') required String targetState,
  }) = _TransitionRequest;

  factory TransitionRequest.fromJson(Map<String, dynamic> json) =>
      _$TransitionRequestFromJson(json);
}
