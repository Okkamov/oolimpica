// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'tracking_models.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

T _$identity<T>(T value) => value;

final _privateConstructorUsedError = UnsupportedError(
    'It seems like you constructed your class using `MyClass._()`. This constructor is only meant to be used by freezed and you are not supposed to need it nor use it.\nPlease check the documentation here for more information: https://github.com/rrousselGit/freezed#adding-getters-and-methods-to-our-models');

TrackingSession _$TrackingSessionFromJson(Map<String, dynamic> json) {
  return _TrackingSession.fromJson(json);
}

/// @nodoc
mixin _$TrackingSession {
  String get id => throw _privateConstructorUsedError;
  @JsonKey(name: 'activity_instance_id')
  String get activityInstanceId => throw _privateConstructorUsedError;
  SessionState get state => throw _privateConstructorUsedError;
  @JsonKey(name: 'point_count')
  int get pointCount => throw _privateConstructorUsedError;
  double get distance => throw _privateConstructorUsedError;
  int get duration => throw _privateConstructorUsedError;
  @JsonKey(name: 'created_at')
  String? get createdAt => throw _privateConstructorUsedError;
  @JsonKey(name: 'updated_at')
  String? get updatedAt => throw _privateConstructorUsedError;

  /// Serializes this TrackingSession to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of TrackingSession
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $TrackingSessionCopyWith<TrackingSession> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $TrackingSessionCopyWith<$Res> {
  factory $TrackingSessionCopyWith(
          TrackingSession value, $Res Function(TrackingSession) then) =
      _$TrackingSessionCopyWithImpl<$Res, TrackingSession>;
  @useResult
  $Res call(
      {String id,
      @JsonKey(name: 'activity_instance_id') String activityInstanceId,
      SessionState state,
      @JsonKey(name: 'point_count') int pointCount,
      double distance,
      int duration,
      @JsonKey(name: 'created_at') String? createdAt,
      @JsonKey(name: 'updated_at') String? updatedAt});
}

/// @nodoc
class _$TrackingSessionCopyWithImpl<$Res, $Val extends TrackingSession>
    implements $TrackingSessionCopyWith<$Res> {
  _$TrackingSessionCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of TrackingSession
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? activityInstanceId = null,
    Object? state = null,
    Object? pointCount = null,
    Object? distance = null,
    Object? duration = null,
    Object? createdAt = freezed,
    Object? updatedAt = freezed,
  }) {
    return _then(_value.copyWith(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      activityInstanceId: null == activityInstanceId
          ? _value.activityInstanceId
          : activityInstanceId // ignore: cast_nullable_to_non_nullable
              as String,
      state: null == state
          ? _value.state
          : state // ignore: cast_nullable_to_non_nullable
              as SessionState,
      pointCount: null == pointCount
          ? _value.pointCount
          : pointCount // ignore: cast_nullable_to_non_nullable
              as int,
      distance: null == distance
          ? _value.distance
          : distance // ignore: cast_nullable_to_non_nullable
              as double,
      duration: null == duration
          ? _value.duration
          : duration // ignore: cast_nullable_to_non_nullable
              as int,
      createdAt: freezed == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String?,
      updatedAt: freezed == updatedAt
          ? _value.updatedAt
          : updatedAt // ignore: cast_nullable_to_non_nullable
              as String?,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$TrackingSessionImplCopyWith<$Res>
    implements $TrackingSessionCopyWith<$Res> {
  factory _$$TrackingSessionImplCopyWith(_$TrackingSessionImpl value,
          $Res Function(_$TrackingSessionImpl) then) =
      __$$TrackingSessionImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {String id,
      @JsonKey(name: 'activity_instance_id') String activityInstanceId,
      SessionState state,
      @JsonKey(name: 'point_count') int pointCount,
      double distance,
      int duration,
      @JsonKey(name: 'created_at') String? createdAt,
      @JsonKey(name: 'updated_at') String? updatedAt});
}

/// @nodoc
class __$$TrackingSessionImplCopyWithImpl<$Res>
    extends _$TrackingSessionCopyWithImpl<$Res, _$TrackingSessionImpl>
    implements _$$TrackingSessionImplCopyWith<$Res> {
  __$$TrackingSessionImplCopyWithImpl(
      _$TrackingSessionImpl _value, $Res Function(_$TrackingSessionImpl) _then)
      : super(_value, _then);

  /// Create a copy of TrackingSession
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? activityInstanceId = null,
    Object? state = null,
    Object? pointCount = null,
    Object? distance = null,
    Object? duration = null,
    Object? createdAt = freezed,
    Object? updatedAt = freezed,
  }) {
    return _then(_$TrackingSessionImpl(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      activityInstanceId: null == activityInstanceId
          ? _value.activityInstanceId
          : activityInstanceId // ignore: cast_nullable_to_non_nullable
              as String,
      state: null == state
          ? _value.state
          : state // ignore: cast_nullable_to_non_nullable
              as SessionState,
      pointCount: null == pointCount
          ? _value.pointCount
          : pointCount // ignore: cast_nullable_to_non_nullable
              as int,
      distance: null == distance
          ? _value.distance
          : distance // ignore: cast_nullable_to_non_nullable
              as double,
      duration: null == duration
          ? _value.duration
          : duration // ignore: cast_nullable_to_non_nullable
              as int,
      createdAt: freezed == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String?,
      updatedAt: freezed == updatedAt
          ? _value.updatedAt
          : updatedAt // ignore: cast_nullable_to_non_nullable
              as String?,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$TrackingSessionImpl implements _TrackingSession {
  const _$TrackingSessionImpl(
      {required this.id,
      @JsonKey(name: 'activity_instance_id') required this.activityInstanceId,
      required this.state,
      @JsonKey(name: 'point_count') this.pointCount = 0,
      this.distance = 0.0,
      this.duration = 0,
      @JsonKey(name: 'created_at') this.createdAt,
      @JsonKey(name: 'updated_at') this.updatedAt});

  factory _$TrackingSessionImpl.fromJson(Map<String, dynamic> json) =>
      _$$TrackingSessionImplFromJson(json);

  @override
  final String id;
  @override
  @JsonKey(name: 'activity_instance_id')
  final String activityInstanceId;
  @override
  final SessionState state;
  @override
  @JsonKey(name: 'point_count')
  final int pointCount;
  @override
  @JsonKey()
  final double distance;
  @override
  @JsonKey()
  final int duration;
  @override
  @JsonKey(name: 'created_at')
  final String? createdAt;
  @override
  @JsonKey(name: 'updated_at')
  final String? updatedAt;

  @override
  String toString() {
    return 'TrackingSession(id: $id, activityInstanceId: $activityInstanceId, state: $state, pointCount: $pointCount, distance: $distance, duration: $duration, createdAt: $createdAt, updatedAt: $updatedAt)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$TrackingSessionImpl &&
            (identical(other.id, id) || other.id == id) &&
            (identical(other.activityInstanceId, activityInstanceId) ||
                other.activityInstanceId == activityInstanceId) &&
            (identical(other.state, state) || other.state == state) &&
            (identical(other.pointCount, pointCount) ||
                other.pointCount == pointCount) &&
            (identical(other.distance, distance) ||
                other.distance == distance) &&
            (identical(other.duration, duration) ||
                other.duration == duration) &&
            (identical(other.createdAt, createdAt) ||
                other.createdAt == createdAt) &&
            (identical(other.updatedAt, updatedAt) ||
                other.updatedAt == updatedAt));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(runtimeType, id, activityInstanceId, state,
      pointCount, distance, duration, createdAt, updatedAt);

  /// Create a copy of TrackingSession
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$TrackingSessionImplCopyWith<_$TrackingSessionImpl> get copyWith =>
      __$$TrackingSessionImplCopyWithImpl<_$TrackingSessionImpl>(
          this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$TrackingSessionImplToJson(
      this,
    );
  }
}

abstract class _TrackingSession implements TrackingSession {
  const factory _TrackingSession(
          {required final String id,
          @JsonKey(name: 'activity_instance_id')
          required final String activityInstanceId,
          required final SessionState state,
          @JsonKey(name: 'point_count') final int pointCount,
          final double distance,
          final int duration,
          @JsonKey(name: 'created_at') final String? createdAt,
          @JsonKey(name: 'updated_at') final String? updatedAt}) =
      _$TrackingSessionImpl;

  factory _TrackingSession.fromJson(Map<String, dynamic> json) =
      _$TrackingSessionImpl.fromJson;

  @override
  String get id;
  @override
  @JsonKey(name: 'activity_instance_id')
  String get activityInstanceId;
  @override
  SessionState get state;
  @override
  @JsonKey(name: 'point_count')
  int get pointCount;
  @override
  double get distance;
  @override
  int get duration;
  @override
  @JsonKey(name: 'created_at')
  String? get createdAt;
  @override
  @JsonKey(name: 'updated_at')
  String? get updatedAt;

  /// Create a copy of TrackingSession
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$TrackingSessionImplCopyWith<_$TrackingSessionImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

TrackingPoint _$TrackingPointFromJson(Map<String, dynamic> json) {
  return _TrackingPoint.fromJson(json);
}

/// @nodoc
mixin _$TrackingPoint {
  DateTime get timestamp => throw _privateConstructorUsedError;
  double get latitude => throw _privateConstructorUsedError;
  double get longitude => throw _privateConstructorUsedError;
  double? get altitude => throw _privateConstructorUsedError;
  double? get speed => throw _privateConstructorUsedError;
  double? get heading => throw _privateConstructorUsedError;
  double? get accuracy => throw _privateConstructorUsedError;
  @JsonKey(name: 'heart_rate')
  int? get heartRate => throw _privateConstructorUsedError;
  int? get cadence => throw _privateConstructorUsedError;
  int? get power => throw _privateConstructorUsedError;

  /// Serializes this TrackingPoint to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of TrackingPoint
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $TrackingPointCopyWith<TrackingPoint> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $TrackingPointCopyWith<$Res> {
  factory $TrackingPointCopyWith(
          TrackingPoint value, $Res Function(TrackingPoint) then) =
      _$TrackingPointCopyWithImpl<$Res, TrackingPoint>;
  @useResult
  $Res call(
      {DateTime timestamp,
      double latitude,
      double longitude,
      double? altitude,
      double? speed,
      double? heading,
      double? accuracy,
      @JsonKey(name: 'heart_rate') int? heartRate,
      int? cadence,
      int? power});
}

/// @nodoc
class _$TrackingPointCopyWithImpl<$Res, $Val extends TrackingPoint>
    implements $TrackingPointCopyWith<$Res> {
  _$TrackingPointCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of TrackingPoint
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? timestamp = null,
    Object? latitude = null,
    Object? longitude = null,
    Object? altitude = freezed,
    Object? speed = freezed,
    Object? heading = freezed,
    Object? accuracy = freezed,
    Object? heartRate = freezed,
    Object? cadence = freezed,
    Object? power = freezed,
  }) {
    return _then(_value.copyWith(
      timestamp: null == timestamp
          ? _value.timestamp
          : timestamp // ignore: cast_nullable_to_non_nullable
              as DateTime,
      latitude: null == latitude
          ? _value.latitude
          : latitude // ignore: cast_nullable_to_non_nullable
              as double,
      longitude: null == longitude
          ? _value.longitude
          : longitude // ignore: cast_nullable_to_non_nullable
              as double,
      altitude: freezed == altitude
          ? _value.altitude
          : altitude // ignore: cast_nullable_to_non_nullable
              as double?,
      speed: freezed == speed
          ? _value.speed
          : speed // ignore: cast_nullable_to_non_nullable
              as double?,
      heading: freezed == heading
          ? _value.heading
          : heading // ignore: cast_nullable_to_non_nullable
              as double?,
      accuracy: freezed == accuracy
          ? _value.accuracy
          : accuracy // ignore: cast_nullable_to_non_nullable
              as double?,
      heartRate: freezed == heartRate
          ? _value.heartRate
          : heartRate // ignore: cast_nullable_to_non_nullable
              as int?,
      cadence: freezed == cadence
          ? _value.cadence
          : cadence // ignore: cast_nullable_to_non_nullable
              as int?,
      power: freezed == power
          ? _value.power
          : power // ignore: cast_nullable_to_non_nullable
              as int?,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$TrackingPointImplCopyWith<$Res>
    implements $TrackingPointCopyWith<$Res> {
  factory _$$TrackingPointImplCopyWith(
          _$TrackingPointImpl value, $Res Function(_$TrackingPointImpl) then) =
      __$$TrackingPointImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {DateTime timestamp,
      double latitude,
      double longitude,
      double? altitude,
      double? speed,
      double? heading,
      double? accuracy,
      @JsonKey(name: 'heart_rate') int? heartRate,
      int? cadence,
      int? power});
}

/// @nodoc
class __$$TrackingPointImplCopyWithImpl<$Res>
    extends _$TrackingPointCopyWithImpl<$Res, _$TrackingPointImpl>
    implements _$$TrackingPointImplCopyWith<$Res> {
  __$$TrackingPointImplCopyWithImpl(
      _$TrackingPointImpl _value, $Res Function(_$TrackingPointImpl) _then)
      : super(_value, _then);

  /// Create a copy of TrackingPoint
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? timestamp = null,
    Object? latitude = null,
    Object? longitude = null,
    Object? altitude = freezed,
    Object? speed = freezed,
    Object? heading = freezed,
    Object? accuracy = freezed,
    Object? heartRate = freezed,
    Object? cadence = freezed,
    Object? power = freezed,
  }) {
    return _then(_$TrackingPointImpl(
      timestamp: null == timestamp
          ? _value.timestamp
          : timestamp // ignore: cast_nullable_to_non_nullable
              as DateTime,
      latitude: null == latitude
          ? _value.latitude
          : latitude // ignore: cast_nullable_to_non_nullable
              as double,
      longitude: null == longitude
          ? _value.longitude
          : longitude // ignore: cast_nullable_to_non_nullable
              as double,
      altitude: freezed == altitude
          ? _value.altitude
          : altitude // ignore: cast_nullable_to_non_nullable
              as double?,
      speed: freezed == speed
          ? _value.speed
          : speed // ignore: cast_nullable_to_non_nullable
              as double?,
      heading: freezed == heading
          ? _value.heading
          : heading // ignore: cast_nullable_to_non_nullable
              as double?,
      accuracy: freezed == accuracy
          ? _value.accuracy
          : accuracy // ignore: cast_nullable_to_non_nullable
              as double?,
      heartRate: freezed == heartRate
          ? _value.heartRate
          : heartRate // ignore: cast_nullable_to_non_nullable
              as int?,
      cadence: freezed == cadence
          ? _value.cadence
          : cadence // ignore: cast_nullable_to_non_nullable
              as int?,
      power: freezed == power
          ? _value.power
          : power // ignore: cast_nullable_to_non_nullable
              as int?,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$TrackingPointImpl implements _TrackingPoint {
  const _$TrackingPointImpl(
      {required this.timestamp,
      required this.latitude,
      required this.longitude,
      this.altitude,
      this.speed,
      this.heading,
      this.accuracy,
      @JsonKey(name: 'heart_rate') this.heartRate,
      this.cadence,
      this.power});

  factory _$TrackingPointImpl.fromJson(Map<String, dynamic> json) =>
      _$$TrackingPointImplFromJson(json);

  @override
  final DateTime timestamp;
  @override
  final double latitude;
  @override
  final double longitude;
  @override
  final double? altitude;
  @override
  final double? speed;
  @override
  final double? heading;
  @override
  final double? accuracy;
  @override
  @JsonKey(name: 'heart_rate')
  final int? heartRate;
  @override
  final int? cadence;
  @override
  final int? power;

  @override
  String toString() {
    return 'TrackingPoint(timestamp: $timestamp, latitude: $latitude, longitude: $longitude, altitude: $altitude, speed: $speed, heading: $heading, accuracy: $accuracy, heartRate: $heartRate, cadence: $cadence, power: $power)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$TrackingPointImpl &&
            (identical(other.timestamp, timestamp) ||
                other.timestamp == timestamp) &&
            (identical(other.latitude, latitude) ||
                other.latitude == latitude) &&
            (identical(other.longitude, longitude) ||
                other.longitude == longitude) &&
            (identical(other.altitude, altitude) ||
                other.altitude == altitude) &&
            (identical(other.speed, speed) || other.speed == speed) &&
            (identical(other.heading, heading) || other.heading == heading) &&
            (identical(other.accuracy, accuracy) ||
                other.accuracy == accuracy) &&
            (identical(other.heartRate, heartRate) ||
                other.heartRate == heartRate) &&
            (identical(other.cadence, cadence) || other.cadence == cadence) &&
            (identical(other.power, power) || other.power == power));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(runtimeType, timestamp, latitude, longitude,
      altitude, speed, heading, accuracy, heartRate, cadence, power);

  /// Create a copy of TrackingPoint
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$TrackingPointImplCopyWith<_$TrackingPointImpl> get copyWith =>
      __$$TrackingPointImplCopyWithImpl<_$TrackingPointImpl>(this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$TrackingPointImplToJson(
      this,
    );
  }
}

abstract class _TrackingPoint implements TrackingPoint {
  const factory _TrackingPoint(
      {required final DateTime timestamp,
      required final double latitude,
      required final double longitude,
      final double? altitude,
      final double? speed,
      final double? heading,
      final double? accuracy,
      @JsonKey(name: 'heart_rate') final int? heartRate,
      final int? cadence,
      final int? power}) = _$TrackingPointImpl;

  factory _TrackingPoint.fromJson(Map<String, dynamic> json) =
      _$TrackingPointImpl.fromJson;

  @override
  DateTime get timestamp;
  @override
  double get latitude;
  @override
  double get longitude;
  @override
  double? get altitude;
  @override
  double? get speed;
  @override
  double? get heading;
  @override
  double? get accuracy;
  @override
  @JsonKey(name: 'heart_rate')
  int? get heartRate;
  @override
  int? get cadence;
  @override
  int? get power;

  /// Create a copy of TrackingPoint
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$TrackingPointImplCopyWith<_$TrackingPointImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

CreateSessionRequest _$CreateSessionRequestFromJson(Map<String, dynamic> json) {
  return _CreateSessionRequest.fromJson(json);
}

/// @nodoc
mixin _$CreateSessionRequest {
  @JsonKey(name: 'activity_instance_id')
  String get activityInstanceId => throw _privateConstructorUsedError;

  /// Serializes this CreateSessionRequest to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of CreateSessionRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $CreateSessionRequestCopyWith<CreateSessionRequest> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $CreateSessionRequestCopyWith<$Res> {
  factory $CreateSessionRequestCopyWith(CreateSessionRequest value,
          $Res Function(CreateSessionRequest) then) =
      _$CreateSessionRequestCopyWithImpl<$Res, CreateSessionRequest>;
  @useResult
  $Res call({@JsonKey(name: 'activity_instance_id') String activityInstanceId});
}

/// @nodoc
class _$CreateSessionRequestCopyWithImpl<$Res,
        $Val extends CreateSessionRequest>
    implements $CreateSessionRequestCopyWith<$Res> {
  _$CreateSessionRequestCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of CreateSessionRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? activityInstanceId = null,
  }) {
    return _then(_value.copyWith(
      activityInstanceId: null == activityInstanceId
          ? _value.activityInstanceId
          : activityInstanceId // ignore: cast_nullable_to_non_nullable
              as String,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$CreateSessionRequestImplCopyWith<$Res>
    implements $CreateSessionRequestCopyWith<$Res> {
  factory _$$CreateSessionRequestImplCopyWith(_$CreateSessionRequestImpl value,
          $Res Function(_$CreateSessionRequestImpl) then) =
      __$$CreateSessionRequestImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call({@JsonKey(name: 'activity_instance_id') String activityInstanceId});
}

/// @nodoc
class __$$CreateSessionRequestImplCopyWithImpl<$Res>
    extends _$CreateSessionRequestCopyWithImpl<$Res, _$CreateSessionRequestImpl>
    implements _$$CreateSessionRequestImplCopyWith<$Res> {
  __$$CreateSessionRequestImplCopyWithImpl(_$CreateSessionRequestImpl _value,
      $Res Function(_$CreateSessionRequestImpl) _then)
      : super(_value, _then);

  /// Create a copy of CreateSessionRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? activityInstanceId = null,
  }) {
    return _then(_$CreateSessionRequestImpl(
      activityInstanceId: null == activityInstanceId
          ? _value.activityInstanceId
          : activityInstanceId // ignore: cast_nullable_to_non_nullable
              as String,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$CreateSessionRequestImpl implements _CreateSessionRequest {
  const _$CreateSessionRequestImpl(
      {@JsonKey(name: 'activity_instance_id')
      required this.activityInstanceId});

  factory _$CreateSessionRequestImpl.fromJson(Map<String, dynamic> json) =>
      _$$CreateSessionRequestImplFromJson(json);

  @override
  @JsonKey(name: 'activity_instance_id')
  final String activityInstanceId;

  @override
  String toString() {
    return 'CreateSessionRequest(activityInstanceId: $activityInstanceId)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$CreateSessionRequestImpl &&
            (identical(other.activityInstanceId, activityInstanceId) ||
                other.activityInstanceId == activityInstanceId));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(runtimeType, activityInstanceId);

  /// Create a copy of CreateSessionRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$CreateSessionRequestImplCopyWith<_$CreateSessionRequestImpl>
      get copyWith =>
          __$$CreateSessionRequestImplCopyWithImpl<_$CreateSessionRequestImpl>(
              this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$CreateSessionRequestImplToJson(
      this,
    );
  }
}

abstract class _CreateSessionRequest implements CreateSessionRequest {
  const factory _CreateSessionRequest(
      {@JsonKey(name: 'activity_instance_id')
      required final String activityInstanceId}) = _$CreateSessionRequestImpl;

  factory _CreateSessionRequest.fromJson(Map<String, dynamic> json) =
      _$CreateSessionRequestImpl.fromJson;

  @override
  @JsonKey(name: 'activity_instance_id')
  String get activityInstanceId;

  /// Create a copy of CreateSessionRequest
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$CreateSessionRequestImplCopyWith<_$CreateSessionRequestImpl>
      get copyWith => throw _privateConstructorUsedError;
}

BatchPointsRequest _$BatchPointsRequestFromJson(Map<String, dynamic> json) {
  return _BatchPointsRequest.fromJson(json);
}

/// @nodoc
mixin _$BatchPointsRequest {
  List<TrackingPoint> get points => throw _privateConstructorUsedError;

  /// Serializes this BatchPointsRequest to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of BatchPointsRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $BatchPointsRequestCopyWith<BatchPointsRequest> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $BatchPointsRequestCopyWith<$Res> {
  factory $BatchPointsRequestCopyWith(
          BatchPointsRequest value, $Res Function(BatchPointsRequest) then) =
      _$BatchPointsRequestCopyWithImpl<$Res, BatchPointsRequest>;
  @useResult
  $Res call({List<TrackingPoint> points});
}

/// @nodoc
class _$BatchPointsRequestCopyWithImpl<$Res, $Val extends BatchPointsRequest>
    implements $BatchPointsRequestCopyWith<$Res> {
  _$BatchPointsRequestCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of BatchPointsRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? points = null,
  }) {
    return _then(_value.copyWith(
      points: null == points
          ? _value.points
          : points // ignore: cast_nullable_to_non_nullable
              as List<TrackingPoint>,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$BatchPointsRequestImplCopyWith<$Res>
    implements $BatchPointsRequestCopyWith<$Res> {
  factory _$$BatchPointsRequestImplCopyWith(_$BatchPointsRequestImpl value,
          $Res Function(_$BatchPointsRequestImpl) then) =
      __$$BatchPointsRequestImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call({List<TrackingPoint> points});
}

/// @nodoc
class __$$BatchPointsRequestImplCopyWithImpl<$Res>
    extends _$BatchPointsRequestCopyWithImpl<$Res, _$BatchPointsRequestImpl>
    implements _$$BatchPointsRequestImplCopyWith<$Res> {
  __$$BatchPointsRequestImplCopyWithImpl(_$BatchPointsRequestImpl _value,
      $Res Function(_$BatchPointsRequestImpl) _then)
      : super(_value, _then);

  /// Create a copy of BatchPointsRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? points = null,
  }) {
    return _then(_$BatchPointsRequestImpl(
      points: null == points
          ? _value._points
          : points // ignore: cast_nullable_to_non_nullable
              as List<TrackingPoint>,
    ));
  }
}

/// @nodoc

@JsonSerializable(explicitToJson: true)
class _$BatchPointsRequestImpl implements _BatchPointsRequest {
  const _$BatchPointsRequestImpl({required final List<TrackingPoint> points})
      : _points = points;

  factory _$BatchPointsRequestImpl.fromJson(Map<String, dynamic> json) =>
      _$$BatchPointsRequestImplFromJson(json);

  final List<TrackingPoint> _points;
  @override
  List<TrackingPoint> get points {
    if (_points is EqualUnmodifiableListView) return _points;
    // ignore: implicit_dynamic_type
    return EqualUnmodifiableListView(_points);
  }

  @override
  String toString() {
    return 'BatchPointsRequest(points: $points)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$BatchPointsRequestImpl &&
            const DeepCollectionEquality().equals(other._points, _points));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode =>
      Object.hash(runtimeType, const DeepCollectionEquality().hash(_points));

  /// Create a copy of BatchPointsRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$BatchPointsRequestImplCopyWith<_$BatchPointsRequestImpl> get copyWith =>
      __$$BatchPointsRequestImplCopyWithImpl<_$BatchPointsRequestImpl>(
          this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$BatchPointsRequestImplToJson(
      this,
    );
  }
}

abstract class _BatchPointsRequest implements BatchPointsRequest {
  const factory _BatchPointsRequest(
      {required final List<TrackingPoint> points}) = _$BatchPointsRequestImpl;

  factory _BatchPointsRequest.fromJson(Map<String, dynamic> json) =
      _$BatchPointsRequestImpl.fromJson;

  @override
  List<TrackingPoint> get points;

  /// Create a copy of BatchPointsRequest
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$BatchPointsRequestImplCopyWith<_$BatchPointsRequestImpl> get copyWith =>
      throw _privateConstructorUsedError;
}
