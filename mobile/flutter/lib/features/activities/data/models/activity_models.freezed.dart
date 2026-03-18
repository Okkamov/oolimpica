// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'activity_models.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

T _$identity<T>(T value) => value;

final _privateConstructorUsedError = UnsupportedError(
    'It seems like you constructed your class using `MyClass._()`. This constructor is only meant to be used by freezed and you are not supposed to need it nor use it.\nPlease check the documentation here for more information: https://github.com/rrousselGit/freezed#adding-getters-and-methods-to-our-models');

ActivityDefinition _$ActivityDefinitionFromJson(Map<String, dynamic> json) {
  return _ActivityDefinition.fromJson(json);
}

/// @nodoc
mixin _$ActivityDefinition {
  String get id => throw _privateConstructorUsedError;
  int get version => throw _privateConstructorUsedError;
  @JsonKey(name: 'author_id')
  String get authorId => throw _privateConstructorUsedError;
  @JsonKey(name: 'sport_id')
  String get sportId => throw _privateConstructorUsedError;
  @JsonKey(name: 'route_id')
  String? get routeId => throw _privateConstructorUsedError;
  String get name => throw _privateConstructorUsedError;
  String? get description => throw _privateConstructorUsedError;
  @JsonKey(name: 'activity_type')
  String get activityType => throw _privateConstructorUsedError;
  String get openness => throw _privateConstructorUsedError;
  String get locality => throw _privateConstructorUsedError;
  String get state => throw _privateConstructorUsedError;
  @JsonKey(name: 'created_at')
  String get createdAt => throw _privateConstructorUsedError;
  @JsonKey(name: 'updated_at')
  String get updatedAt => throw _privateConstructorUsedError;

  /// Serializes this ActivityDefinition to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of ActivityDefinition
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $ActivityDefinitionCopyWith<ActivityDefinition> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $ActivityDefinitionCopyWith<$Res> {
  factory $ActivityDefinitionCopyWith(
          ActivityDefinition value, $Res Function(ActivityDefinition) then) =
      _$ActivityDefinitionCopyWithImpl<$Res, ActivityDefinition>;
  @useResult
  $Res call(
      {String id,
      int version,
      @JsonKey(name: 'author_id') String authorId,
      @JsonKey(name: 'sport_id') String sportId,
      @JsonKey(name: 'route_id') String? routeId,
      String name,
      String? description,
      @JsonKey(name: 'activity_type') String activityType,
      String openness,
      String locality,
      String state,
      @JsonKey(name: 'created_at') String createdAt,
      @JsonKey(name: 'updated_at') String updatedAt});
}

/// @nodoc
class _$ActivityDefinitionCopyWithImpl<$Res, $Val extends ActivityDefinition>
    implements $ActivityDefinitionCopyWith<$Res> {
  _$ActivityDefinitionCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of ActivityDefinition
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? version = null,
    Object? authorId = null,
    Object? sportId = null,
    Object? routeId = freezed,
    Object? name = null,
    Object? description = freezed,
    Object? activityType = null,
    Object? openness = null,
    Object? locality = null,
    Object? state = null,
    Object? createdAt = null,
    Object? updatedAt = null,
  }) {
    return _then(_value.copyWith(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      version: null == version
          ? _value.version
          : version // ignore: cast_nullable_to_non_nullable
              as int,
      authorId: null == authorId
          ? _value.authorId
          : authorId // ignore: cast_nullable_to_non_nullable
              as String,
      sportId: null == sportId
          ? _value.sportId
          : sportId // ignore: cast_nullable_to_non_nullable
              as String,
      routeId: freezed == routeId
          ? _value.routeId
          : routeId // ignore: cast_nullable_to_non_nullable
              as String?,
      name: null == name
          ? _value.name
          : name // ignore: cast_nullable_to_non_nullable
              as String,
      description: freezed == description
          ? _value.description
          : description // ignore: cast_nullable_to_non_nullable
              as String?,
      activityType: null == activityType
          ? _value.activityType
          : activityType // ignore: cast_nullable_to_non_nullable
              as String,
      openness: null == openness
          ? _value.openness
          : openness // ignore: cast_nullable_to_non_nullable
              as String,
      locality: null == locality
          ? _value.locality
          : locality // ignore: cast_nullable_to_non_nullable
              as String,
      state: null == state
          ? _value.state
          : state // ignore: cast_nullable_to_non_nullable
              as String,
      createdAt: null == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String,
      updatedAt: null == updatedAt
          ? _value.updatedAt
          : updatedAt // ignore: cast_nullable_to_non_nullable
              as String,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$ActivityDefinitionImplCopyWith<$Res>
    implements $ActivityDefinitionCopyWith<$Res> {
  factory _$$ActivityDefinitionImplCopyWith(_$ActivityDefinitionImpl value,
          $Res Function(_$ActivityDefinitionImpl) then) =
      __$$ActivityDefinitionImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {String id,
      int version,
      @JsonKey(name: 'author_id') String authorId,
      @JsonKey(name: 'sport_id') String sportId,
      @JsonKey(name: 'route_id') String? routeId,
      String name,
      String? description,
      @JsonKey(name: 'activity_type') String activityType,
      String openness,
      String locality,
      String state,
      @JsonKey(name: 'created_at') String createdAt,
      @JsonKey(name: 'updated_at') String updatedAt});
}

/// @nodoc
class __$$ActivityDefinitionImplCopyWithImpl<$Res>
    extends _$ActivityDefinitionCopyWithImpl<$Res, _$ActivityDefinitionImpl>
    implements _$$ActivityDefinitionImplCopyWith<$Res> {
  __$$ActivityDefinitionImplCopyWithImpl(_$ActivityDefinitionImpl _value,
      $Res Function(_$ActivityDefinitionImpl) _then)
      : super(_value, _then);

  /// Create a copy of ActivityDefinition
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? version = null,
    Object? authorId = null,
    Object? sportId = null,
    Object? routeId = freezed,
    Object? name = null,
    Object? description = freezed,
    Object? activityType = null,
    Object? openness = null,
    Object? locality = null,
    Object? state = null,
    Object? createdAt = null,
    Object? updatedAt = null,
  }) {
    return _then(_$ActivityDefinitionImpl(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      version: null == version
          ? _value.version
          : version // ignore: cast_nullable_to_non_nullable
              as int,
      authorId: null == authorId
          ? _value.authorId
          : authorId // ignore: cast_nullable_to_non_nullable
              as String,
      sportId: null == sportId
          ? _value.sportId
          : sportId // ignore: cast_nullable_to_non_nullable
              as String,
      routeId: freezed == routeId
          ? _value.routeId
          : routeId // ignore: cast_nullable_to_non_nullable
              as String?,
      name: null == name
          ? _value.name
          : name // ignore: cast_nullable_to_non_nullable
              as String,
      description: freezed == description
          ? _value.description
          : description // ignore: cast_nullable_to_non_nullable
              as String?,
      activityType: null == activityType
          ? _value.activityType
          : activityType // ignore: cast_nullable_to_non_nullable
              as String,
      openness: null == openness
          ? _value.openness
          : openness // ignore: cast_nullable_to_non_nullable
              as String,
      locality: null == locality
          ? _value.locality
          : locality // ignore: cast_nullable_to_non_nullable
              as String,
      state: null == state
          ? _value.state
          : state // ignore: cast_nullable_to_non_nullable
              as String,
      createdAt: null == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String,
      updatedAt: null == updatedAt
          ? _value.updatedAt
          : updatedAt // ignore: cast_nullable_to_non_nullable
              as String,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$ActivityDefinitionImpl implements _ActivityDefinition {
  const _$ActivityDefinitionImpl(
      {required this.id,
      required this.version,
      @JsonKey(name: 'author_id') required this.authorId,
      @JsonKey(name: 'sport_id') required this.sportId,
      @JsonKey(name: 'route_id') this.routeId,
      required this.name,
      this.description,
      @JsonKey(name: 'activity_type') required this.activityType,
      required this.openness,
      required this.locality,
      required this.state,
      @JsonKey(name: 'created_at') required this.createdAt,
      @JsonKey(name: 'updated_at') required this.updatedAt});

  factory _$ActivityDefinitionImpl.fromJson(Map<String, dynamic> json) =>
      _$$ActivityDefinitionImplFromJson(json);

  @override
  final String id;
  @override
  final int version;
  @override
  @JsonKey(name: 'author_id')
  final String authorId;
  @override
  @JsonKey(name: 'sport_id')
  final String sportId;
  @override
  @JsonKey(name: 'route_id')
  final String? routeId;
  @override
  final String name;
  @override
  final String? description;
  @override
  @JsonKey(name: 'activity_type')
  final String activityType;
  @override
  final String openness;
  @override
  final String locality;
  @override
  final String state;
  @override
  @JsonKey(name: 'created_at')
  final String createdAt;
  @override
  @JsonKey(name: 'updated_at')
  final String updatedAt;

  @override
  String toString() {
    return 'ActivityDefinition(id: $id, version: $version, authorId: $authorId, sportId: $sportId, routeId: $routeId, name: $name, description: $description, activityType: $activityType, openness: $openness, locality: $locality, state: $state, createdAt: $createdAt, updatedAt: $updatedAt)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$ActivityDefinitionImpl &&
            (identical(other.id, id) || other.id == id) &&
            (identical(other.version, version) || other.version == version) &&
            (identical(other.authorId, authorId) ||
                other.authorId == authorId) &&
            (identical(other.sportId, sportId) || other.sportId == sportId) &&
            (identical(other.routeId, routeId) || other.routeId == routeId) &&
            (identical(other.name, name) || other.name == name) &&
            (identical(other.description, description) ||
                other.description == description) &&
            (identical(other.activityType, activityType) ||
                other.activityType == activityType) &&
            (identical(other.openness, openness) ||
                other.openness == openness) &&
            (identical(other.locality, locality) ||
                other.locality == locality) &&
            (identical(other.state, state) || other.state == state) &&
            (identical(other.createdAt, createdAt) ||
                other.createdAt == createdAt) &&
            (identical(other.updatedAt, updatedAt) ||
                other.updatedAt == updatedAt));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(
      runtimeType,
      id,
      version,
      authorId,
      sportId,
      routeId,
      name,
      description,
      activityType,
      openness,
      locality,
      state,
      createdAt,
      updatedAt);

  /// Create a copy of ActivityDefinition
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$ActivityDefinitionImplCopyWith<_$ActivityDefinitionImpl> get copyWith =>
      __$$ActivityDefinitionImplCopyWithImpl<_$ActivityDefinitionImpl>(
          this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$ActivityDefinitionImplToJson(
      this,
    );
  }
}

abstract class _ActivityDefinition implements ActivityDefinition {
  const factory _ActivityDefinition(
          {required final String id,
          required final int version,
          @JsonKey(name: 'author_id') required final String authorId,
          @JsonKey(name: 'sport_id') required final String sportId,
          @JsonKey(name: 'route_id') final String? routeId,
          required final String name,
          final String? description,
          @JsonKey(name: 'activity_type') required final String activityType,
          required final String openness,
          required final String locality,
          required final String state,
          @JsonKey(name: 'created_at') required final String createdAt,
          @JsonKey(name: 'updated_at') required final String updatedAt}) =
      _$ActivityDefinitionImpl;

  factory _ActivityDefinition.fromJson(Map<String, dynamic> json) =
      _$ActivityDefinitionImpl.fromJson;

  @override
  String get id;
  @override
  int get version;
  @override
  @JsonKey(name: 'author_id')
  String get authorId;
  @override
  @JsonKey(name: 'sport_id')
  String get sportId;
  @override
  @JsonKey(name: 'route_id')
  String? get routeId;
  @override
  String get name;
  @override
  String? get description;
  @override
  @JsonKey(name: 'activity_type')
  String get activityType;
  @override
  String get openness;
  @override
  String get locality;
  @override
  String get state;
  @override
  @JsonKey(name: 'created_at')
  String get createdAt;
  @override
  @JsonKey(name: 'updated_at')
  String get updatedAt;

  /// Create a copy of ActivityDefinition
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$ActivityDefinitionImplCopyWith<_$ActivityDefinitionImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

ActivityInstance _$ActivityInstanceFromJson(Map<String, dynamic> json) {
  return _ActivityInstance.fromJson(json);
}

/// @nodoc
mixin _$ActivityInstance {
  String get id => throw _privateConstructorUsedError;
  @JsonKey(name: 'definition_id')
  String get definitionId => throw _privateConstructorUsedError;
  String get state => throw _privateConstructorUsedError;
  @JsonKey(name: 'started_at')
  String? get startedAt => throw _privateConstructorUsedError;
  @JsonKey(name: 'completed_at')
  String? get completedAt => throw _privateConstructorUsedError;
  @JsonKey(name: 'created_at')
  String get createdAt => throw _privateConstructorUsedError;
  @JsonKey(name: 'updated_at')
  String get updatedAt => throw _privateConstructorUsedError;

  /// Serializes this ActivityInstance to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of ActivityInstance
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $ActivityInstanceCopyWith<ActivityInstance> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $ActivityInstanceCopyWith<$Res> {
  factory $ActivityInstanceCopyWith(
          ActivityInstance value, $Res Function(ActivityInstance) then) =
      _$ActivityInstanceCopyWithImpl<$Res, ActivityInstance>;
  @useResult
  $Res call(
      {String id,
      @JsonKey(name: 'definition_id') String definitionId,
      String state,
      @JsonKey(name: 'started_at') String? startedAt,
      @JsonKey(name: 'completed_at') String? completedAt,
      @JsonKey(name: 'created_at') String createdAt,
      @JsonKey(name: 'updated_at') String updatedAt});
}

/// @nodoc
class _$ActivityInstanceCopyWithImpl<$Res, $Val extends ActivityInstance>
    implements $ActivityInstanceCopyWith<$Res> {
  _$ActivityInstanceCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of ActivityInstance
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? definitionId = null,
    Object? state = null,
    Object? startedAt = freezed,
    Object? completedAt = freezed,
    Object? createdAt = null,
    Object? updatedAt = null,
  }) {
    return _then(_value.copyWith(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      definitionId: null == definitionId
          ? _value.definitionId
          : definitionId // ignore: cast_nullable_to_non_nullable
              as String,
      state: null == state
          ? _value.state
          : state // ignore: cast_nullable_to_non_nullable
              as String,
      startedAt: freezed == startedAt
          ? _value.startedAt
          : startedAt // ignore: cast_nullable_to_non_nullable
              as String?,
      completedAt: freezed == completedAt
          ? _value.completedAt
          : completedAt // ignore: cast_nullable_to_non_nullable
              as String?,
      createdAt: null == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String,
      updatedAt: null == updatedAt
          ? _value.updatedAt
          : updatedAt // ignore: cast_nullable_to_non_nullable
              as String,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$ActivityInstanceImplCopyWith<$Res>
    implements $ActivityInstanceCopyWith<$Res> {
  factory _$$ActivityInstanceImplCopyWith(_$ActivityInstanceImpl value,
          $Res Function(_$ActivityInstanceImpl) then) =
      __$$ActivityInstanceImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {String id,
      @JsonKey(name: 'definition_id') String definitionId,
      String state,
      @JsonKey(name: 'started_at') String? startedAt,
      @JsonKey(name: 'completed_at') String? completedAt,
      @JsonKey(name: 'created_at') String createdAt,
      @JsonKey(name: 'updated_at') String updatedAt});
}

/// @nodoc
class __$$ActivityInstanceImplCopyWithImpl<$Res>
    extends _$ActivityInstanceCopyWithImpl<$Res, _$ActivityInstanceImpl>
    implements _$$ActivityInstanceImplCopyWith<$Res> {
  __$$ActivityInstanceImplCopyWithImpl(_$ActivityInstanceImpl _value,
      $Res Function(_$ActivityInstanceImpl) _then)
      : super(_value, _then);

  /// Create a copy of ActivityInstance
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? definitionId = null,
    Object? state = null,
    Object? startedAt = freezed,
    Object? completedAt = freezed,
    Object? createdAt = null,
    Object? updatedAt = null,
  }) {
    return _then(_$ActivityInstanceImpl(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      definitionId: null == definitionId
          ? _value.definitionId
          : definitionId // ignore: cast_nullable_to_non_nullable
              as String,
      state: null == state
          ? _value.state
          : state // ignore: cast_nullable_to_non_nullable
              as String,
      startedAt: freezed == startedAt
          ? _value.startedAt
          : startedAt // ignore: cast_nullable_to_non_nullable
              as String?,
      completedAt: freezed == completedAt
          ? _value.completedAt
          : completedAt // ignore: cast_nullable_to_non_nullable
              as String?,
      createdAt: null == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String,
      updatedAt: null == updatedAt
          ? _value.updatedAt
          : updatedAt // ignore: cast_nullable_to_non_nullable
              as String,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$ActivityInstanceImpl implements _ActivityInstance {
  const _$ActivityInstanceImpl(
      {required this.id,
      @JsonKey(name: 'definition_id') required this.definitionId,
      required this.state,
      @JsonKey(name: 'started_at') this.startedAt,
      @JsonKey(name: 'completed_at') this.completedAt,
      @JsonKey(name: 'created_at') required this.createdAt,
      @JsonKey(name: 'updated_at') required this.updatedAt});

  factory _$ActivityInstanceImpl.fromJson(Map<String, dynamic> json) =>
      _$$ActivityInstanceImplFromJson(json);

  @override
  final String id;
  @override
  @JsonKey(name: 'definition_id')
  final String definitionId;
  @override
  final String state;
  @override
  @JsonKey(name: 'started_at')
  final String? startedAt;
  @override
  @JsonKey(name: 'completed_at')
  final String? completedAt;
  @override
  @JsonKey(name: 'created_at')
  final String createdAt;
  @override
  @JsonKey(name: 'updated_at')
  final String updatedAt;

  @override
  String toString() {
    return 'ActivityInstance(id: $id, definitionId: $definitionId, state: $state, startedAt: $startedAt, completedAt: $completedAt, createdAt: $createdAt, updatedAt: $updatedAt)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$ActivityInstanceImpl &&
            (identical(other.id, id) || other.id == id) &&
            (identical(other.definitionId, definitionId) ||
                other.definitionId == definitionId) &&
            (identical(other.state, state) || other.state == state) &&
            (identical(other.startedAt, startedAt) ||
                other.startedAt == startedAt) &&
            (identical(other.completedAt, completedAt) ||
                other.completedAt == completedAt) &&
            (identical(other.createdAt, createdAt) ||
                other.createdAt == createdAt) &&
            (identical(other.updatedAt, updatedAt) ||
                other.updatedAt == updatedAt));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(runtimeType, id, definitionId, state,
      startedAt, completedAt, createdAt, updatedAt);

  /// Create a copy of ActivityInstance
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$ActivityInstanceImplCopyWith<_$ActivityInstanceImpl> get copyWith =>
      __$$ActivityInstanceImplCopyWithImpl<_$ActivityInstanceImpl>(
          this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$ActivityInstanceImplToJson(
      this,
    );
  }
}

abstract class _ActivityInstance implements ActivityInstance {
  const factory _ActivityInstance(
          {required final String id,
          @JsonKey(name: 'definition_id') required final String definitionId,
          required final String state,
          @JsonKey(name: 'started_at') final String? startedAt,
          @JsonKey(name: 'completed_at') final String? completedAt,
          @JsonKey(name: 'created_at') required final String createdAt,
          @JsonKey(name: 'updated_at') required final String updatedAt}) =
      _$ActivityInstanceImpl;

  factory _ActivityInstance.fromJson(Map<String, dynamic> json) =
      _$ActivityInstanceImpl.fromJson;

  @override
  String get id;
  @override
  @JsonKey(name: 'definition_id')
  String get definitionId;
  @override
  String get state;
  @override
  @JsonKey(name: 'started_at')
  String? get startedAt;
  @override
  @JsonKey(name: 'completed_at')
  String? get completedAt;
  @override
  @JsonKey(name: 'created_at')
  String get createdAt;
  @override
  @JsonKey(name: 'updated_at')
  String get updatedAt;

  /// Create a copy of ActivityInstance
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$ActivityInstanceImplCopyWith<_$ActivityInstanceImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

CreateActivityRequest _$CreateActivityRequestFromJson(
    Map<String, dynamic> json) {
  return _CreateActivityRequest.fromJson(json);
}

/// @nodoc
mixin _$CreateActivityRequest {
  String get name => throw _privateConstructorUsedError;
  @JsonKey(name: 'sport_id')
  String get sportId => throw _privateConstructorUsedError;
  @JsonKey(name: 'route_id')
  String? get routeId => throw _privateConstructorUsedError;
  String? get description => throw _privateConstructorUsedError;
  @JsonKey(name: 'activity_type')
  String get activityType => throw _privateConstructorUsedError;
  String get openness => throw _privateConstructorUsedError;
  String get locality => throw _privateConstructorUsedError;
  @JsonKey(name: 'time_constraint')
  Map<String, dynamic>? get timeConstraint =>
      throw _privateConstructorUsedError;
  List<Map<String, dynamic>>? get roles => throw _privateConstructorUsedError;
  Map<String, dynamic>? get scoring => throw _privateConstructorUsedError;
  @JsonKey(name: 'additional_settings')
  Map<String, dynamic>? get additionalSettings =>
      throw _privateConstructorUsedError;
  @JsonKey(name: 'parent_id')
  String? get parentId => throw _privateConstructorUsedError;

  /// Serializes this CreateActivityRequest to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of CreateActivityRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $CreateActivityRequestCopyWith<CreateActivityRequest> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $CreateActivityRequestCopyWith<$Res> {
  factory $CreateActivityRequestCopyWith(CreateActivityRequest value,
          $Res Function(CreateActivityRequest) then) =
      _$CreateActivityRequestCopyWithImpl<$Res, CreateActivityRequest>;
  @useResult
  $Res call(
      {String name,
      @JsonKey(name: 'sport_id') String sportId,
      @JsonKey(name: 'route_id') String? routeId,
      String? description,
      @JsonKey(name: 'activity_type') String activityType,
      String openness,
      String locality,
      @JsonKey(name: 'time_constraint') Map<String, dynamic>? timeConstraint,
      List<Map<String, dynamic>>? roles,
      Map<String, dynamic>? scoring,
      @JsonKey(name: 'additional_settings')
      Map<String, dynamic>? additionalSettings,
      @JsonKey(name: 'parent_id') String? parentId});
}

/// @nodoc
class _$CreateActivityRequestCopyWithImpl<$Res,
        $Val extends CreateActivityRequest>
    implements $CreateActivityRequestCopyWith<$Res> {
  _$CreateActivityRequestCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of CreateActivityRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? name = null,
    Object? sportId = null,
    Object? routeId = freezed,
    Object? description = freezed,
    Object? activityType = null,
    Object? openness = null,
    Object? locality = null,
    Object? timeConstraint = freezed,
    Object? roles = freezed,
    Object? scoring = freezed,
    Object? additionalSettings = freezed,
    Object? parentId = freezed,
  }) {
    return _then(_value.copyWith(
      name: null == name
          ? _value.name
          : name // ignore: cast_nullable_to_non_nullable
              as String,
      sportId: null == sportId
          ? _value.sportId
          : sportId // ignore: cast_nullable_to_non_nullable
              as String,
      routeId: freezed == routeId
          ? _value.routeId
          : routeId // ignore: cast_nullable_to_non_nullable
              as String?,
      description: freezed == description
          ? _value.description
          : description // ignore: cast_nullable_to_non_nullable
              as String?,
      activityType: null == activityType
          ? _value.activityType
          : activityType // ignore: cast_nullable_to_non_nullable
              as String,
      openness: null == openness
          ? _value.openness
          : openness // ignore: cast_nullable_to_non_nullable
              as String,
      locality: null == locality
          ? _value.locality
          : locality // ignore: cast_nullable_to_non_nullable
              as String,
      timeConstraint: freezed == timeConstraint
          ? _value.timeConstraint
          : timeConstraint // ignore: cast_nullable_to_non_nullable
              as Map<String, dynamic>?,
      roles: freezed == roles
          ? _value.roles
          : roles // ignore: cast_nullable_to_non_nullable
              as List<Map<String, dynamic>>?,
      scoring: freezed == scoring
          ? _value.scoring
          : scoring // ignore: cast_nullable_to_non_nullable
              as Map<String, dynamic>?,
      additionalSettings: freezed == additionalSettings
          ? _value.additionalSettings
          : additionalSettings // ignore: cast_nullable_to_non_nullable
              as Map<String, dynamic>?,
      parentId: freezed == parentId
          ? _value.parentId
          : parentId // ignore: cast_nullable_to_non_nullable
              as String?,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$CreateActivityRequestImplCopyWith<$Res>
    implements $CreateActivityRequestCopyWith<$Res> {
  factory _$$CreateActivityRequestImplCopyWith(
          _$CreateActivityRequestImpl value,
          $Res Function(_$CreateActivityRequestImpl) then) =
      __$$CreateActivityRequestImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {String name,
      @JsonKey(name: 'sport_id') String sportId,
      @JsonKey(name: 'route_id') String? routeId,
      String? description,
      @JsonKey(name: 'activity_type') String activityType,
      String openness,
      String locality,
      @JsonKey(name: 'time_constraint') Map<String, dynamic>? timeConstraint,
      List<Map<String, dynamic>>? roles,
      Map<String, dynamic>? scoring,
      @JsonKey(name: 'additional_settings')
      Map<String, dynamic>? additionalSettings,
      @JsonKey(name: 'parent_id') String? parentId});
}

/// @nodoc
class __$$CreateActivityRequestImplCopyWithImpl<$Res>
    extends _$CreateActivityRequestCopyWithImpl<$Res,
        _$CreateActivityRequestImpl>
    implements _$$CreateActivityRequestImplCopyWith<$Res> {
  __$$CreateActivityRequestImplCopyWithImpl(_$CreateActivityRequestImpl _value,
      $Res Function(_$CreateActivityRequestImpl) _then)
      : super(_value, _then);

  /// Create a copy of CreateActivityRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? name = null,
    Object? sportId = null,
    Object? routeId = freezed,
    Object? description = freezed,
    Object? activityType = null,
    Object? openness = null,
    Object? locality = null,
    Object? timeConstraint = freezed,
    Object? roles = freezed,
    Object? scoring = freezed,
    Object? additionalSettings = freezed,
    Object? parentId = freezed,
  }) {
    return _then(_$CreateActivityRequestImpl(
      name: null == name
          ? _value.name
          : name // ignore: cast_nullable_to_non_nullable
              as String,
      sportId: null == sportId
          ? _value.sportId
          : sportId // ignore: cast_nullable_to_non_nullable
              as String,
      routeId: freezed == routeId
          ? _value.routeId
          : routeId // ignore: cast_nullable_to_non_nullable
              as String?,
      description: freezed == description
          ? _value.description
          : description // ignore: cast_nullable_to_non_nullable
              as String?,
      activityType: null == activityType
          ? _value.activityType
          : activityType // ignore: cast_nullable_to_non_nullable
              as String,
      openness: null == openness
          ? _value.openness
          : openness // ignore: cast_nullable_to_non_nullable
              as String,
      locality: null == locality
          ? _value.locality
          : locality // ignore: cast_nullable_to_non_nullable
              as String,
      timeConstraint: freezed == timeConstraint
          ? _value._timeConstraint
          : timeConstraint // ignore: cast_nullable_to_non_nullable
              as Map<String, dynamic>?,
      roles: freezed == roles
          ? _value._roles
          : roles // ignore: cast_nullable_to_non_nullable
              as List<Map<String, dynamic>>?,
      scoring: freezed == scoring
          ? _value._scoring
          : scoring // ignore: cast_nullable_to_non_nullable
              as Map<String, dynamic>?,
      additionalSettings: freezed == additionalSettings
          ? _value._additionalSettings
          : additionalSettings // ignore: cast_nullable_to_non_nullable
              as Map<String, dynamic>?,
      parentId: freezed == parentId
          ? _value.parentId
          : parentId // ignore: cast_nullable_to_non_nullable
              as String?,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$CreateActivityRequestImpl implements _CreateActivityRequest {
  const _$CreateActivityRequestImpl(
      {required this.name,
      @JsonKey(name: 'sport_id') required this.sportId,
      @JsonKey(name: 'route_id') this.routeId,
      this.description,
      @JsonKey(name: 'activity_type') required this.activityType,
      required this.openness,
      required this.locality,
      @JsonKey(name: 'time_constraint')
      final Map<String, dynamic>? timeConstraint,
      final List<Map<String, dynamic>>? roles,
      final Map<String, dynamic>? scoring,
      @JsonKey(name: 'additional_settings')
      final Map<String, dynamic>? additionalSettings,
      @JsonKey(name: 'parent_id') this.parentId})
      : _timeConstraint = timeConstraint,
        _roles = roles,
        _scoring = scoring,
        _additionalSettings = additionalSettings;

  factory _$CreateActivityRequestImpl.fromJson(Map<String, dynamic> json) =>
      _$$CreateActivityRequestImplFromJson(json);

  @override
  final String name;
  @override
  @JsonKey(name: 'sport_id')
  final String sportId;
  @override
  @JsonKey(name: 'route_id')
  final String? routeId;
  @override
  final String? description;
  @override
  @JsonKey(name: 'activity_type')
  final String activityType;
  @override
  final String openness;
  @override
  final String locality;
  final Map<String, dynamic>? _timeConstraint;
  @override
  @JsonKey(name: 'time_constraint')
  Map<String, dynamic>? get timeConstraint {
    final value = _timeConstraint;
    if (value == null) return null;
    if (_timeConstraint is EqualUnmodifiableMapView) return _timeConstraint;
    // ignore: implicit_dynamic_type
    return EqualUnmodifiableMapView(value);
  }

  final List<Map<String, dynamic>>? _roles;
  @override
  List<Map<String, dynamic>>? get roles {
    final value = _roles;
    if (value == null) return null;
    if (_roles is EqualUnmodifiableListView) return _roles;
    // ignore: implicit_dynamic_type
    return EqualUnmodifiableListView(value);
  }

  final Map<String, dynamic>? _scoring;
  @override
  Map<String, dynamic>? get scoring {
    final value = _scoring;
    if (value == null) return null;
    if (_scoring is EqualUnmodifiableMapView) return _scoring;
    // ignore: implicit_dynamic_type
    return EqualUnmodifiableMapView(value);
  }

  final Map<String, dynamic>? _additionalSettings;
  @override
  @JsonKey(name: 'additional_settings')
  Map<String, dynamic>? get additionalSettings {
    final value = _additionalSettings;
    if (value == null) return null;
    if (_additionalSettings is EqualUnmodifiableMapView)
      return _additionalSettings;
    // ignore: implicit_dynamic_type
    return EqualUnmodifiableMapView(value);
  }

  @override
  @JsonKey(name: 'parent_id')
  final String? parentId;

  @override
  String toString() {
    return 'CreateActivityRequest(name: $name, sportId: $sportId, routeId: $routeId, description: $description, activityType: $activityType, openness: $openness, locality: $locality, timeConstraint: $timeConstraint, roles: $roles, scoring: $scoring, additionalSettings: $additionalSettings, parentId: $parentId)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$CreateActivityRequestImpl &&
            (identical(other.name, name) || other.name == name) &&
            (identical(other.sportId, sportId) || other.sportId == sportId) &&
            (identical(other.routeId, routeId) || other.routeId == routeId) &&
            (identical(other.description, description) ||
                other.description == description) &&
            (identical(other.activityType, activityType) ||
                other.activityType == activityType) &&
            (identical(other.openness, openness) ||
                other.openness == openness) &&
            (identical(other.locality, locality) ||
                other.locality == locality) &&
            const DeepCollectionEquality()
                .equals(other._timeConstraint, _timeConstraint) &&
            const DeepCollectionEquality().equals(other._roles, _roles) &&
            const DeepCollectionEquality().equals(other._scoring, _scoring) &&
            const DeepCollectionEquality()
                .equals(other._additionalSettings, _additionalSettings) &&
            (identical(other.parentId, parentId) ||
                other.parentId == parentId));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(
      runtimeType,
      name,
      sportId,
      routeId,
      description,
      activityType,
      openness,
      locality,
      const DeepCollectionEquality().hash(_timeConstraint),
      const DeepCollectionEquality().hash(_roles),
      const DeepCollectionEquality().hash(_scoring),
      const DeepCollectionEquality().hash(_additionalSettings),
      parentId);

  /// Create a copy of CreateActivityRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$CreateActivityRequestImplCopyWith<_$CreateActivityRequestImpl>
      get copyWith => __$$CreateActivityRequestImplCopyWithImpl<
          _$CreateActivityRequestImpl>(this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$CreateActivityRequestImplToJson(
      this,
    );
  }
}

abstract class _CreateActivityRequest implements CreateActivityRequest {
  const factory _CreateActivityRequest(
          {required final String name,
          @JsonKey(name: 'sport_id') required final String sportId,
          @JsonKey(name: 'route_id') final String? routeId,
          final String? description,
          @JsonKey(name: 'activity_type') required final String activityType,
          required final String openness,
          required final String locality,
          @JsonKey(name: 'time_constraint')
          final Map<String, dynamic>? timeConstraint,
          final List<Map<String, dynamic>>? roles,
          final Map<String, dynamic>? scoring,
          @JsonKey(name: 'additional_settings')
          final Map<String, dynamic>? additionalSettings,
          @JsonKey(name: 'parent_id') final String? parentId}) =
      _$CreateActivityRequestImpl;

  factory _CreateActivityRequest.fromJson(Map<String, dynamic> json) =
      _$CreateActivityRequestImpl.fromJson;

  @override
  String get name;
  @override
  @JsonKey(name: 'sport_id')
  String get sportId;
  @override
  @JsonKey(name: 'route_id')
  String? get routeId;
  @override
  String? get description;
  @override
  @JsonKey(name: 'activity_type')
  String get activityType;
  @override
  String get openness;
  @override
  String get locality;
  @override
  @JsonKey(name: 'time_constraint')
  Map<String, dynamic>? get timeConstraint;
  @override
  List<Map<String, dynamic>>? get roles;
  @override
  Map<String, dynamic>? get scoring;
  @override
  @JsonKey(name: 'additional_settings')
  Map<String, dynamic>? get additionalSettings;
  @override
  @JsonKey(name: 'parent_id')
  String? get parentId;

  /// Create a copy of CreateActivityRequest
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$CreateActivityRequestImplCopyWith<_$CreateActivityRequestImpl>
      get copyWith => throw _privateConstructorUsedError;
}

ActivityFilter _$ActivityFilterFromJson(Map<String, dynamic> json) {
  return _ActivityFilter.fromJson(json);
}

/// @nodoc
mixin _$ActivityFilter {
  @JsonKey(name: 'sport_id')
  String? get sportId => throw _privateConstructorUsedError;
  @JsonKey(name: 'activity_type')
  String? get activityType => throw _privateConstructorUsedError;
  String? get state => throw _privateConstructorUsedError;
  int get limit => throw _privateConstructorUsedError;
  int get offset => throw _privateConstructorUsedError;

  /// Serializes this ActivityFilter to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of ActivityFilter
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $ActivityFilterCopyWith<ActivityFilter> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $ActivityFilterCopyWith<$Res> {
  factory $ActivityFilterCopyWith(
          ActivityFilter value, $Res Function(ActivityFilter) then) =
      _$ActivityFilterCopyWithImpl<$Res, ActivityFilter>;
  @useResult
  $Res call(
      {@JsonKey(name: 'sport_id') String? sportId,
      @JsonKey(name: 'activity_type') String? activityType,
      String? state,
      int limit,
      int offset});
}

/// @nodoc
class _$ActivityFilterCopyWithImpl<$Res, $Val extends ActivityFilter>
    implements $ActivityFilterCopyWith<$Res> {
  _$ActivityFilterCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of ActivityFilter
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? sportId = freezed,
    Object? activityType = freezed,
    Object? state = freezed,
    Object? limit = null,
    Object? offset = null,
  }) {
    return _then(_value.copyWith(
      sportId: freezed == sportId
          ? _value.sportId
          : sportId // ignore: cast_nullable_to_non_nullable
              as String?,
      activityType: freezed == activityType
          ? _value.activityType
          : activityType // ignore: cast_nullable_to_non_nullable
              as String?,
      state: freezed == state
          ? _value.state
          : state // ignore: cast_nullable_to_non_nullable
              as String?,
      limit: null == limit
          ? _value.limit
          : limit // ignore: cast_nullable_to_non_nullable
              as int,
      offset: null == offset
          ? _value.offset
          : offset // ignore: cast_nullable_to_non_nullable
              as int,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$ActivityFilterImplCopyWith<$Res>
    implements $ActivityFilterCopyWith<$Res> {
  factory _$$ActivityFilterImplCopyWith(_$ActivityFilterImpl value,
          $Res Function(_$ActivityFilterImpl) then) =
      __$$ActivityFilterImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {@JsonKey(name: 'sport_id') String? sportId,
      @JsonKey(name: 'activity_type') String? activityType,
      String? state,
      int limit,
      int offset});
}

/// @nodoc
class __$$ActivityFilterImplCopyWithImpl<$Res>
    extends _$ActivityFilterCopyWithImpl<$Res, _$ActivityFilterImpl>
    implements _$$ActivityFilterImplCopyWith<$Res> {
  __$$ActivityFilterImplCopyWithImpl(
      _$ActivityFilterImpl _value, $Res Function(_$ActivityFilterImpl) _then)
      : super(_value, _then);

  /// Create a copy of ActivityFilter
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? sportId = freezed,
    Object? activityType = freezed,
    Object? state = freezed,
    Object? limit = null,
    Object? offset = null,
  }) {
    return _then(_$ActivityFilterImpl(
      sportId: freezed == sportId
          ? _value.sportId
          : sportId // ignore: cast_nullable_to_non_nullable
              as String?,
      activityType: freezed == activityType
          ? _value.activityType
          : activityType // ignore: cast_nullable_to_non_nullable
              as String?,
      state: freezed == state
          ? _value.state
          : state // ignore: cast_nullable_to_non_nullable
              as String?,
      limit: null == limit
          ? _value.limit
          : limit // ignore: cast_nullable_to_non_nullable
              as int,
      offset: null == offset
          ? _value.offset
          : offset // ignore: cast_nullable_to_non_nullable
              as int,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$ActivityFilterImpl implements _ActivityFilter {
  const _$ActivityFilterImpl(
      {@JsonKey(name: 'sport_id') this.sportId,
      @JsonKey(name: 'activity_type') this.activityType,
      this.state,
      this.limit = 20,
      this.offset = 0});

  factory _$ActivityFilterImpl.fromJson(Map<String, dynamic> json) =>
      _$$ActivityFilterImplFromJson(json);

  @override
  @JsonKey(name: 'sport_id')
  final String? sportId;
  @override
  @JsonKey(name: 'activity_type')
  final String? activityType;
  @override
  final String? state;
  @override
  @JsonKey()
  final int limit;
  @override
  @JsonKey()
  final int offset;

  @override
  String toString() {
    return 'ActivityFilter(sportId: $sportId, activityType: $activityType, state: $state, limit: $limit, offset: $offset)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$ActivityFilterImpl &&
            (identical(other.sportId, sportId) || other.sportId == sportId) &&
            (identical(other.activityType, activityType) ||
                other.activityType == activityType) &&
            (identical(other.state, state) || other.state == state) &&
            (identical(other.limit, limit) || other.limit == limit) &&
            (identical(other.offset, offset) || other.offset == offset));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode =>
      Object.hash(runtimeType, sportId, activityType, state, limit, offset);

  /// Create a copy of ActivityFilter
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$ActivityFilterImplCopyWith<_$ActivityFilterImpl> get copyWith =>
      __$$ActivityFilterImplCopyWithImpl<_$ActivityFilterImpl>(
          this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$ActivityFilterImplToJson(
      this,
    );
  }
}

abstract class _ActivityFilter implements ActivityFilter {
  const factory _ActivityFilter(
      {@JsonKey(name: 'sport_id') final String? sportId,
      @JsonKey(name: 'activity_type') final String? activityType,
      final String? state,
      final int limit,
      final int offset}) = _$ActivityFilterImpl;

  factory _ActivityFilter.fromJson(Map<String, dynamic> json) =
      _$ActivityFilterImpl.fromJson;

  @override
  @JsonKey(name: 'sport_id')
  String? get sportId;
  @override
  @JsonKey(name: 'activity_type')
  String? get activityType;
  @override
  String? get state;
  @override
  int get limit;
  @override
  int get offset;

  /// Create a copy of ActivityFilter
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$ActivityFilterImplCopyWith<_$ActivityFilterImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

TransitionRequest _$TransitionRequestFromJson(Map<String, dynamic> json) {
  return _TransitionRequest.fromJson(json);
}

/// @nodoc
mixin _$TransitionRequest {
  @JsonKey(name: 'current_state')
  String get currentState => throw _privateConstructorUsedError;
  @JsonKey(name: 'target_state')
  String get targetState => throw _privateConstructorUsedError;

  /// Serializes this TransitionRequest to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of TransitionRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $TransitionRequestCopyWith<TransitionRequest> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $TransitionRequestCopyWith<$Res> {
  factory $TransitionRequestCopyWith(
          TransitionRequest value, $Res Function(TransitionRequest) then) =
      _$TransitionRequestCopyWithImpl<$Res, TransitionRequest>;
  @useResult
  $Res call(
      {@JsonKey(name: 'current_state') String currentState,
      @JsonKey(name: 'target_state') String targetState});
}

/// @nodoc
class _$TransitionRequestCopyWithImpl<$Res, $Val extends TransitionRequest>
    implements $TransitionRequestCopyWith<$Res> {
  _$TransitionRequestCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of TransitionRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? currentState = null,
    Object? targetState = null,
  }) {
    return _then(_value.copyWith(
      currentState: null == currentState
          ? _value.currentState
          : currentState // ignore: cast_nullable_to_non_nullable
              as String,
      targetState: null == targetState
          ? _value.targetState
          : targetState // ignore: cast_nullable_to_non_nullable
              as String,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$TransitionRequestImplCopyWith<$Res>
    implements $TransitionRequestCopyWith<$Res> {
  factory _$$TransitionRequestImplCopyWith(_$TransitionRequestImpl value,
          $Res Function(_$TransitionRequestImpl) then) =
      __$$TransitionRequestImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {@JsonKey(name: 'current_state') String currentState,
      @JsonKey(name: 'target_state') String targetState});
}

/// @nodoc
class __$$TransitionRequestImplCopyWithImpl<$Res>
    extends _$TransitionRequestCopyWithImpl<$Res, _$TransitionRequestImpl>
    implements _$$TransitionRequestImplCopyWith<$Res> {
  __$$TransitionRequestImplCopyWithImpl(_$TransitionRequestImpl _value,
      $Res Function(_$TransitionRequestImpl) _then)
      : super(_value, _then);

  /// Create a copy of TransitionRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? currentState = null,
    Object? targetState = null,
  }) {
    return _then(_$TransitionRequestImpl(
      currentState: null == currentState
          ? _value.currentState
          : currentState // ignore: cast_nullable_to_non_nullable
              as String,
      targetState: null == targetState
          ? _value.targetState
          : targetState // ignore: cast_nullable_to_non_nullable
              as String,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$TransitionRequestImpl implements _TransitionRequest {
  const _$TransitionRequestImpl(
      {@JsonKey(name: 'current_state') required this.currentState,
      @JsonKey(name: 'target_state') required this.targetState});

  factory _$TransitionRequestImpl.fromJson(Map<String, dynamic> json) =>
      _$$TransitionRequestImplFromJson(json);

  @override
  @JsonKey(name: 'current_state')
  final String currentState;
  @override
  @JsonKey(name: 'target_state')
  final String targetState;

  @override
  String toString() {
    return 'TransitionRequest(currentState: $currentState, targetState: $targetState)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$TransitionRequestImpl &&
            (identical(other.currentState, currentState) ||
                other.currentState == currentState) &&
            (identical(other.targetState, targetState) ||
                other.targetState == targetState));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(runtimeType, currentState, targetState);

  /// Create a copy of TransitionRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$TransitionRequestImplCopyWith<_$TransitionRequestImpl> get copyWith =>
      __$$TransitionRequestImplCopyWithImpl<_$TransitionRequestImpl>(
          this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$TransitionRequestImplToJson(
      this,
    );
  }
}

abstract class _TransitionRequest implements TransitionRequest {
  const factory _TransitionRequest(
          {@JsonKey(name: 'current_state') required final String currentState,
          @JsonKey(name: 'target_state') required final String targetState}) =
      _$TransitionRequestImpl;

  factory _TransitionRequest.fromJson(Map<String, dynamic> json) =
      _$TransitionRequestImpl.fromJson;

  @override
  @JsonKey(name: 'current_state')
  String get currentState;
  @override
  @JsonKey(name: 'target_state')
  String get targetState;

  /// Create a copy of TransitionRequest
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$TransitionRequestImplCopyWith<_$TransitionRequestImpl> get copyWith =>
      throw _privateConstructorUsedError;
}
