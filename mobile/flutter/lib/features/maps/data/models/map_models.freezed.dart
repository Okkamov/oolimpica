// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'map_models.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

T _$identity<T>(T value) => value;

final _privateConstructorUsedError = UnsupportedError(
    'It seems like you constructed your class using `MyClass._()`. This constructor is only meant to be used by freezed and you are not supposed to need it nor use it.\nPlease check the documentation here for more information: https://github.com/rrousselGit/freezed#adding-getters-and-methods-to-our-models');

MapRoute _$MapRouteFromJson(Map<String, dynamic> json) {
  return _MapRoute.fromJson(json);
}

/// @nodoc
mixin _$MapRoute {
  String get id => throw _privateConstructorUsedError;
  String get name => throw _privateConstructorUsedError;
  @JsonKey(fromJson: _waypointsFromJson, toJson: _waypointsToJson)
  List<LatLng> get waypoints => throw _privateConstructorUsedError;
  @JsonKey(name: 'distance_meters')
  double get distanceMeters => throw _privateConstructorUsedError;
  @JsonKey(name: 'created_at')
  String? get createdAt => throw _privateConstructorUsedError;

  /// Serializes this MapRoute to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of MapRoute
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $MapRouteCopyWith<MapRoute> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $MapRouteCopyWith<$Res> {
  factory $MapRouteCopyWith(MapRoute value, $Res Function(MapRoute) then) =
      _$MapRouteCopyWithImpl<$Res, MapRoute>;
  @useResult
  $Res call(
      {String id,
      String name,
      @JsonKey(fromJson: _waypointsFromJson, toJson: _waypointsToJson)
      List<LatLng> waypoints,
      @JsonKey(name: 'distance_meters') double distanceMeters,
      @JsonKey(name: 'created_at') String? createdAt});
}

/// @nodoc
class _$MapRouteCopyWithImpl<$Res, $Val extends MapRoute>
    implements $MapRouteCopyWith<$Res> {
  _$MapRouteCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of MapRoute
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? name = null,
    Object? waypoints = null,
    Object? distanceMeters = null,
    Object? createdAt = freezed,
  }) {
    return _then(_value.copyWith(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      name: null == name
          ? _value.name
          : name // ignore: cast_nullable_to_non_nullable
              as String,
      waypoints: null == waypoints
          ? _value.waypoints
          : waypoints // ignore: cast_nullable_to_non_nullable
              as List<LatLng>,
      distanceMeters: null == distanceMeters
          ? _value.distanceMeters
          : distanceMeters // ignore: cast_nullable_to_non_nullable
              as double,
      createdAt: freezed == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String?,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$MapRouteImplCopyWith<$Res>
    implements $MapRouteCopyWith<$Res> {
  factory _$$MapRouteImplCopyWith(
          _$MapRouteImpl value, $Res Function(_$MapRouteImpl) then) =
      __$$MapRouteImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {String id,
      String name,
      @JsonKey(fromJson: _waypointsFromJson, toJson: _waypointsToJson)
      List<LatLng> waypoints,
      @JsonKey(name: 'distance_meters') double distanceMeters,
      @JsonKey(name: 'created_at') String? createdAt});
}

/// @nodoc
class __$$MapRouteImplCopyWithImpl<$Res>
    extends _$MapRouteCopyWithImpl<$Res, _$MapRouteImpl>
    implements _$$MapRouteImplCopyWith<$Res> {
  __$$MapRouteImplCopyWithImpl(
      _$MapRouteImpl _value, $Res Function(_$MapRouteImpl) _then)
      : super(_value, _then);

  /// Create a copy of MapRoute
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? name = null,
    Object? waypoints = null,
    Object? distanceMeters = null,
    Object? createdAt = freezed,
  }) {
    return _then(_$MapRouteImpl(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      name: null == name
          ? _value.name
          : name // ignore: cast_nullable_to_non_nullable
              as String,
      waypoints: null == waypoints
          ? _value._waypoints
          : waypoints // ignore: cast_nullable_to_non_nullable
              as List<LatLng>,
      distanceMeters: null == distanceMeters
          ? _value.distanceMeters
          : distanceMeters // ignore: cast_nullable_to_non_nullable
              as double,
      createdAt: freezed == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String?,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$MapRouteImpl implements _MapRoute {
  const _$MapRouteImpl(
      {required this.id,
      required this.name,
      @JsonKey(fromJson: _waypointsFromJson, toJson: _waypointsToJson)
      required final List<LatLng> waypoints,
      @JsonKey(name: 'distance_meters') this.distanceMeters = 0.0,
      @JsonKey(name: 'created_at') this.createdAt})
      : _waypoints = waypoints;

  factory _$MapRouteImpl.fromJson(Map<String, dynamic> json) =>
      _$$MapRouteImplFromJson(json);

  @override
  final String id;
  @override
  final String name;
  final List<LatLng> _waypoints;
  @override
  @JsonKey(fromJson: _waypointsFromJson, toJson: _waypointsToJson)
  List<LatLng> get waypoints {
    if (_waypoints is EqualUnmodifiableListView) return _waypoints;
    // ignore: implicit_dynamic_type
    return EqualUnmodifiableListView(_waypoints);
  }

  @override
  @JsonKey(name: 'distance_meters')
  final double distanceMeters;
  @override
  @JsonKey(name: 'created_at')
  final String? createdAt;

  @override
  String toString() {
    return 'MapRoute(id: $id, name: $name, waypoints: $waypoints, distanceMeters: $distanceMeters, createdAt: $createdAt)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$MapRouteImpl &&
            (identical(other.id, id) || other.id == id) &&
            (identical(other.name, name) || other.name == name) &&
            const DeepCollectionEquality()
                .equals(other._waypoints, _waypoints) &&
            (identical(other.distanceMeters, distanceMeters) ||
                other.distanceMeters == distanceMeters) &&
            (identical(other.createdAt, createdAt) ||
                other.createdAt == createdAt));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(
      runtimeType,
      id,
      name,
      const DeepCollectionEquality().hash(_waypoints),
      distanceMeters,
      createdAt);

  /// Create a copy of MapRoute
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$MapRouteImplCopyWith<_$MapRouteImpl> get copyWith =>
      __$$MapRouteImplCopyWithImpl<_$MapRouteImpl>(this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$MapRouteImplToJson(
      this,
    );
  }
}

abstract class _MapRoute implements MapRoute {
  const factory _MapRoute(
      {required final String id,
      required final String name,
      @JsonKey(fromJson: _waypointsFromJson, toJson: _waypointsToJson)
      required final List<LatLng> waypoints,
      @JsonKey(name: 'distance_meters') final double distanceMeters,
      @JsonKey(name: 'created_at') final String? createdAt}) = _$MapRouteImpl;

  factory _MapRoute.fromJson(Map<String, dynamic> json) =
      _$MapRouteImpl.fromJson;

  @override
  String get id;
  @override
  String get name;
  @override
  @JsonKey(fromJson: _waypointsFromJson, toJson: _waypointsToJson)
  List<LatLng> get waypoints;
  @override
  @JsonKey(name: 'distance_meters')
  double get distanceMeters;
  @override
  @JsonKey(name: 'created_at')
  String? get createdAt;

  /// Create a copy of MapRoute
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$MapRouteImplCopyWith<_$MapRouteImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

PointOfInterest _$PointOfInterestFromJson(Map<String, dynamic> json) {
  return _PointOfInterest.fromJson(json);
}

/// @nodoc
mixin _$PointOfInterest {
  String get id => throw _privateConstructorUsedError;
  String get name => throw _privateConstructorUsedError;
  String get type => throw _privateConstructorUsedError;
  double get latitude => throw _privateConstructorUsedError;
  double get longitude => throw _privateConstructorUsedError;

  /// Serializes this PointOfInterest to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of PointOfInterest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $PointOfInterestCopyWith<PointOfInterest> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $PointOfInterestCopyWith<$Res> {
  factory $PointOfInterestCopyWith(
          PointOfInterest value, $Res Function(PointOfInterest) then) =
      _$PointOfInterestCopyWithImpl<$Res, PointOfInterest>;
  @useResult
  $Res call(
      {String id, String name, String type, double latitude, double longitude});
}

/// @nodoc
class _$PointOfInterestCopyWithImpl<$Res, $Val extends PointOfInterest>
    implements $PointOfInterestCopyWith<$Res> {
  _$PointOfInterestCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of PointOfInterest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? name = null,
    Object? type = null,
    Object? latitude = null,
    Object? longitude = null,
  }) {
    return _then(_value.copyWith(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      name: null == name
          ? _value.name
          : name // ignore: cast_nullable_to_non_nullable
              as String,
      type: null == type
          ? _value.type
          : type // ignore: cast_nullable_to_non_nullable
              as String,
      latitude: null == latitude
          ? _value.latitude
          : latitude // ignore: cast_nullable_to_non_nullable
              as double,
      longitude: null == longitude
          ? _value.longitude
          : longitude // ignore: cast_nullable_to_non_nullable
              as double,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$PointOfInterestImplCopyWith<$Res>
    implements $PointOfInterestCopyWith<$Res> {
  factory _$$PointOfInterestImplCopyWith(_$PointOfInterestImpl value,
          $Res Function(_$PointOfInterestImpl) then) =
      __$$PointOfInterestImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {String id, String name, String type, double latitude, double longitude});
}

/// @nodoc
class __$$PointOfInterestImplCopyWithImpl<$Res>
    extends _$PointOfInterestCopyWithImpl<$Res, _$PointOfInterestImpl>
    implements _$$PointOfInterestImplCopyWith<$Res> {
  __$$PointOfInterestImplCopyWithImpl(
      _$PointOfInterestImpl _value, $Res Function(_$PointOfInterestImpl) _then)
      : super(_value, _then);

  /// Create a copy of PointOfInterest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? name = null,
    Object? type = null,
    Object? latitude = null,
    Object? longitude = null,
  }) {
    return _then(_$PointOfInterestImpl(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      name: null == name
          ? _value.name
          : name // ignore: cast_nullable_to_non_nullable
              as String,
      type: null == type
          ? _value.type
          : type // ignore: cast_nullable_to_non_nullable
              as String,
      latitude: null == latitude
          ? _value.latitude
          : latitude // ignore: cast_nullable_to_non_nullable
              as double,
      longitude: null == longitude
          ? _value.longitude
          : longitude // ignore: cast_nullable_to_non_nullable
              as double,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$PointOfInterestImpl implements _PointOfInterest {
  const _$PointOfInterestImpl(
      {required this.id,
      required this.name,
      required this.type,
      required this.latitude,
      required this.longitude});

  factory _$PointOfInterestImpl.fromJson(Map<String, dynamic> json) =>
      _$$PointOfInterestImplFromJson(json);

  @override
  final String id;
  @override
  final String name;
  @override
  final String type;
  @override
  final double latitude;
  @override
  final double longitude;

  @override
  String toString() {
    return 'PointOfInterest(id: $id, name: $name, type: $type, latitude: $latitude, longitude: $longitude)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$PointOfInterestImpl &&
            (identical(other.id, id) || other.id == id) &&
            (identical(other.name, name) || other.name == name) &&
            (identical(other.type, type) || other.type == type) &&
            (identical(other.latitude, latitude) ||
                other.latitude == latitude) &&
            (identical(other.longitude, longitude) ||
                other.longitude == longitude));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode =>
      Object.hash(runtimeType, id, name, type, latitude, longitude);

  /// Create a copy of PointOfInterest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$PointOfInterestImplCopyWith<_$PointOfInterestImpl> get copyWith =>
      __$$PointOfInterestImplCopyWithImpl<_$PointOfInterestImpl>(
          this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$PointOfInterestImplToJson(
      this,
    );
  }
}

abstract class _PointOfInterest implements PointOfInterest {
  const factory _PointOfInterest(
      {required final String id,
      required final String name,
      required final String type,
      required final double latitude,
      required final double longitude}) = _$PointOfInterestImpl;

  factory _PointOfInterest.fromJson(Map<String, dynamic> json) =
      _$PointOfInterestImpl.fromJson;

  @override
  String get id;
  @override
  String get name;
  @override
  String get type;
  @override
  double get latitude;
  @override
  double get longitude;

  /// Create a copy of PointOfInterest
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$PointOfInterestImplCopyWith<_$PointOfInterestImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

GeoPoint _$GeoPointFromJson(Map<String, dynamic> json) {
  return _GeoPoint.fromJson(json);
}

/// @nodoc
mixin _$GeoPoint {
  double get latitude => throw _privateConstructorUsedError;
  double get longitude => throw _privateConstructorUsedError;

  /// Serializes this GeoPoint to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of GeoPoint
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $GeoPointCopyWith<GeoPoint> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $GeoPointCopyWith<$Res> {
  factory $GeoPointCopyWith(GeoPoint value, $Res Function(GeoPoint) then) =
      _$GeoPointCopyWithImpl<$Res, GeoPoint>;
  @useResult
  $Res call({double latitude, double longitude});
}

/// @nodoc
class _$GeoPointCopyWithImpl<$Res, $Val extends GeoPoint>
    implements $GeoPointCopyWith<$Res> {
  _$GeoPointCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of GeoPoint
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? latitude = null,
    Object? longitude = null,
  }) {
    return _then(_value.copyWith(
      latitude: null == latitude
          ? _value.latitude
          : latitude // ignore: cast_nullable_to_non_nullable
              as double,
      longitude: null == longitude
          ? _value.longitude
          : longitude // ignore: cast_nullable_to_non_nullable
              as double,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$GeoPointImplCopyWith<$Res>
    implements $GeoPointCopyWith<$Res> {
  factory _$$GeoPointImplCopyWith(
          _$GeoPointImpl value, $Res Function(_$GeoPointImpl) then) =
      __$$GeoPointImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call({double latitude, double longitude});
}

/// @nodoc
class __$$GeoPointImplCopyWithImpl<$Res>
    extends _$GeoPointCopyWithImpl<$Res, _$GeoPointImpl>
    implements _$$GeoPointImplCopyWith<$Res> {
  __$$GeoPointImplCopyWithImpl(
      _$GeoPointImpl _value, $Res Function(_$GeoPointImpl) _then)
      : super(_value, _then);

  /// Create a copy of GeoPoint
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? latitude = null,
    Object? longitude = null,
  }) {
    return _then(_$GeoPointImpl(
      latitude: null == latitude
          ? _value.latitude
          : latitude // ignore: cast_nullable_to_non_nullable
              as double,
      longitude: null == longitude
          ? _value.longitude
          : longitude // ignore: cast_nullable_to_non_nullable
              as double,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$GeoPointImpl implements _GeoPoint {
  const _$GeoPointImpl({required this.latitude, required this.longitude});

  factory _$GeoPointImpl.fromJson(Map<String, dynamic> json) =>
      _$$GeoPointImplFromJson(json);

  @override
  final double latitude;
  @override
  final double longitude;

  @override
  String toString() {
    return 'GeoPoint(latitude: $latitude, longitude: $longitude)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$GeoPointImpl &&
            (identical(other.latitude, latitude) ||
                other.latitude == latitude) &&
            (identical(other.longitude, longitude) ||
                other.longitude == longitude));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(runtimeType, latitude, longitude);

  /// Create a copy of GeoPoint
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$GeoPointImplCopyWith<_$GeoPointImpl> get copyWith =>
      __$$GeoPointImplCopyWithImpl<_$GeoPointImpl>(this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$GeoPointImplToJson(
      this,
    );
  }
}

abstract class _GeoPoint implements GeoPoint {
  const factory _GeoPoint(
      {required final double latitude,
      required final double longitude}) = _$GeoPointImpl;

  factory _GeoPoint.fromJson(Map<String, dynamic> json) =
      _$GeoPointImpl.fromJson;

  @override
  double get latitude;
  @override
  double get longitude;

  /// Create a copy of GeoPoint
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$GeoPointImplCopyWith<_$GeoPointImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

GeoFenceResult _$GeoFenceResultFromJson(Map<String, dynamic> json) {
  return _GeoFenceResult.fromJson(json);
}

/// @nodoc
mixin _$GeoFenceResult {
  bool get inside => throw _privateConstructorUsedError;
  @JsonKey(name: 'distance_to_edge')
  double get distanceToEdge => throw _privateConstructorUsedError;

  /// Serializes this GeoFenceResult to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of GeoFenceResult
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $GeoFenceResultCopyWith<GeoFenceResult> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $GeoFenceResultCopyWith<$Res> {
  factory $GeoFenceResultCopyWith(
          GeoFenceResult value, $Res Function(GeoFenceResult) then) =
      _$GeoFenceResultCopyWithImpl<$Res, GeoFenceResult>;
  @useResult
  $Res call(
      {bool inside, @JsonKey(name: 'distance_to_edge') double distanceToEdge});
}

/// @nodoc
class _$GeoFenceResultCopyWithImpl<$Res, $Val extends GeoFenceResult>
    implements $GeoFenceResultCopyWith<$Res> {
  _$GeoFenceResultCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of GeoFenceResult
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? inside = null,
    Object? distanceToEdge = null,
  }) {
    return _then(_value.copyWith(
      inside: null == inside
          ? _value.inside
          : inside // ignore: cast_nullable_to_non_nullable
              as bool,
      distanceToEdge: null == distanceToEdge
          ? _value.distanceToEdge
          : distanceToEdge // ignore: cast_nullable_to_non_nullable
              as double,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$GeoFenceResultImplCopyWith<$Res>
    implements $GeoFenceResultCopyWith<$Res> {
  factory _$$GeoFenceResultImplCopyWith(_$GeoFenceResultImpl value,
          $Res Function(_$GeoFenceResultImpl) then) =
      __$$GeoFenceResultImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {bool inside, @JsonKey(name: 'distance_to_edge') double distanceToEdge});
}

/// @nodoc
class __$$GeoFenceResultImplCopyWithImpl<$Res>
    extends _$GeoFenceResultCopyWithImpl<$Res, _$GeoFenceResultImpl>
    implements _$$GeoFenceResultImplCopyWith<$Res> {
  __$$GeoFenceResultImplCopyWithImpl(
      _$GeoFenceResultImpl _value, $Res Function(_$GeoFenceResultImpl) _then)
      : super(_value, _then);

  /// Create a copy of GeoFenceResult
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? inside = null,
    Object? distanceToEdge = null,
  }) {
    return _then(_$GeoFenceResultImpl(
      inside: null == inside
          ? _value.inside
          : inside // ignore: cast_nullable_to_non_nullable
              as bool,
      distanceToEdge: null == distanceToEdge
          ? _value.distanceToEdge
          : distanceToEdge // ignore: cast_nullable_to_non_nullable
              as double,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$GeoFenceResultImpl implements _GeoFenceResult {
  const _$GeoFenceResultImpl(
      {required this.inside,
      @JsonKey(name: 'distance_to_edge') this.distanceToEdge = 0.0});

  factory _$GeoFenceResultImpl.fromJson(Map<String, dynamic> json) =>
      _$$GeoFenceResultImplFromJson(json);

  @override
  final bool inside;
  @override
  @JsonKey(name: 'distance_to_edge')
  final double distanceToEdge;

  @override
  String toString() {
    return 'GeoFenceResult(inside: $inside, distanceToEdge: $distanceToEdge)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$GeoFenceResultImpl &&
            (identical(other.inside, inside) || other.inside == inside) &&
            (identical(other.distanceToEdge, distanceToEdge) ||
                other.distanceToEdge == distanceToEdge));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(runtimeType, inside, distanceToEdge);

  /// Create a copy of GeoFenceResult
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$GeoFenceResultImplCopyWith<_$GeoFenceResultImpl> get copyWith =>
      __$$GeoFenceResultImplCopyWithImpl<_$GeoFenceResultImpl>(
          this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$GeoFenceResultImplToJson(
      this,
    );
  }
}

abstract class _GeoFenceResult implements GeoFenceResult {
  const factory _GeoFenceResult(
          {required final bool inside,
          @JsonKey(name: 'distance_to_edge') final double distanceToEdge}) =
      _$GeoFenceResultImpl;

  factory _GeoFenceResult.fromJson(Map<String, dynamic> json) =
      _$GeoFenceResultImpl.fromJson;

  @override
  bool get inside;
  @override
  @JsonKey(name: 'distance_to_edge')
  double get distanceToEdge;

  /// Create a copy of GeoFenceResult
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$GeoFenceResultImplCopyWith<_$GeoFenceResultImpl> get copyWith =>
      throw _privateConstructorUsedError;
}
