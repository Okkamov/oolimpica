// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'media_models.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

T _$identity<T>(T value) => value;

final _privateConstructorUsedError = UnsupportedError(
    'It seems like you constructed your class using `MyClass._()`. This constructor is only meant to be used by freezed and you are not supposed to need it nor use it.\nPlease check the documentation here for more information: https://github.com/rrousselGit/freezed#adding-getters-and-methods-to-our-models');

MediaAsset _$MediaAssetFromJson(Map<String, dynamic> json) {
  return _MediaAsset.fromJson(json);
}

/// @nodoc
mixin _$MediaAsset {
  String get id => throw _privateConstructorUsedError;
  String get filename => throw _privateConstructorUsedError;
  @JsonKey(name: 'content_type')
  String get contentType => throw _privateConstructorUsedError;
  String get url => throw _privateConstructorUsedError;
  @JsonKey(name: 'thumbnail_url')
  String? get thumbnailUrl => throw _privateConstructorUsedError;
  @JsonKey(name: 'size_bytes')
  int get sizeBytes => throw _privateConstructorUsedError;
  @JsonKey(name: 'created_at')
  String get createdAt => throw _privateConstructorUsedError;

  /// Serializes this MediaAsset to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of MediaAsset
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $MediaAssetCopyWith<MediaAsset> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $MediaAssetCopyWith<$Res> {
  factory $MediaAssetCopyWith(
          MediaAsset value, $Res Function(MediaAsset) then) =
      _$MediaAssetCopyWithImpl<$Res, MediaAsset>;
  @useResult
  $Res call(
      {String id,
      String filename,
      @JsonKey(name: 'content_type') String contentType,
      String url,
      @JsonKey(name: 'thumbnail_url') String? thumbnailUrl,
      @JsonKey(name: 'size_bytes') int sizeBytes,
      @JsonKey(name: 'created_at') String createdAt});
}

/// @nodoc
class _$MediaAssetCopyWithImpl<$Res, $Val extends MediaAsset>
    implements $MediaAssetCopyWith<$Res> {
  _$MediaAssetCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of MediaAsset
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? filename = null,
    Object? contentType = null,
    Object? url = null,
    Object? thumbnailUrl = freezed,
    Object? sizeBytes = null,
    Object? createdAt = null,
  }) {
    return _then(_value.copyWith(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      filename: null == filename
          ? _value.filename
          : filename // ignore: cast_nullable_to_non_nullable
              as String,
      contentType: null == contentType
          ? _value.contentType
          : contentType // ignore: cast_nullable_to_non_nullable
              as String,
      url: null == url
          ? _value.url
          : url // ignore: cast_nullable_to_non_nullable
              as String,
      thumbnailUrl: freezed == thumbnailUrl
          ? _value.thumbnailUrl
          : thumbnailUrl // ignore: cast_nullable_to_non_nullable
              as String?,
      sizeBytes: null == sizeBytes
          ? _value.sizeBytes
          : sizeBytes // ignore: cast_nullable_to_non_nullable
              as int,
      createdAt: null == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$MediaAssetImplCopyWith<$Res>
    implements $MediaAssetCopyWith<$Res> {
  factory _$$MediaAssetImplCopyWith(
          _$MediaAssetImpl value, $Res Function(_$MediaAssetImpl) then) =
      __$$MediaAssetImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {String id,
      String filename,
      @JsonKey(name: 'content_type') String contentType,
      String url,
      @JsonKey(name: 'thumbnail_url') String? thumbnailUrl,
      @JsonKey(name: 'size_bytes') int sizeBytes,
      @JsonKey(name: 'created_at') String createdAt});
}

/// @nodoc
class __$$MediaAssetImplCopyWithImpl<$Res>
    extends _$MediaAssetCopyWithImpl<$Res, _$MediaAssetImpl>
    implements _$$MediaAssetImplCopyWith<$Res> {
  __$$MediaAssetImplCopyWithImpl(
      _$MediaAssetImpl _value, $Res Function(_$MediaAssetImpl) _then)
      : super(_value, _then);

  /// Create a copy of MediaAsset
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? id = null,
    Object? filename = null,
    Object? contentType = null,
    Object? url = null,
    Object? thumbnailUrl = freezed,
    Object? sizeBytes = null,
    Object? createdAt = null,
  }) {
    return _then(_$MediaAssetImpl(
      id: null == id
          ? _value.id
          : id // ignore: cast_nullable_to_non_nullable
              as String,
      filename: null == filename
          ? _value.filename
          : filename // ignore: cast_nullable_to_non_nullable
              as String,
      contentType: null == contentType
          ? _value.contentType
          : contentType // ignore: cast_nullable_to_non_nullable
              as String,
      url: null == url
          ? _value.url
          : url // ignore: cast_nullable_to_non_nullable
              as String,
      thumbnailUrl: freezed == thumbnailUrl
          ? _value.thumbnailUrl
          : thumbnailUrl // ignore: cast_nullable_to_non_nullable
              as String?,
      sizeBytes: null == sizeBytes
          ? _value.sizeBytes
          : sizeBytes // ignore: cast_nullable_to_non_nullable
              as int,
      createdAt: null == createdAt
          ? _value.createdAt
          : createdAt // ignore: cast_nullable_to_non_nullable
              as String,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$MediaAssetImpl implements _MediaAsset {
  const _$MediaAssetImpl(
      {required this.id,
      required this.filename,
      @JsonKey(name: 'content_type') required this.contentType,
      required this.url,
      @JsonKey(name: 'thumbnail_url') this.thumbnailUrl,
      @JsonKey(name: 'size_bytes') required this.sizeBytes,
      @JsonKey(name: 'created_at') required this.createdAt});

  factory _$MediaAssetImpl.fromJson(Map<String, dynamic> json) =>
      _$$MediaAssetImplFromJson(json);

  @override
  final String id;
  @override
  final String filename;
  @override
  @JsonKey(name: 'content_type')
  final String contentType;
  @override
  final String url;
  @override
  @JsonKey(name: 'thumbnail_url')
  final String? thumbnailUrl;
  @override
  @JsonKey(name: 'size_bytes')
  final int sizeBytes;
  @override
  @JsonKey(name: 'created_at')
  final String createdAt;

  @override
  String toString() {
    return 'MediaAsset(id: $id, filename: $filename, contentType: $contentType, url: $url, thumbnailUrl: $thumbnailUrl, sizeBytes: $sizeBytes, createdAt: $createdAt)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$MediaAssetImpl &&
            (identical(other.id, id) || other.id == id) &&
            (identical(other.filename, filename) ||
                other.filename == filename) &&
            (identical(other.contentType, contentType) ||
                other.contentType == contentType) &&
            (identical(other.url, url) || other.url == url) &&
            (identical(other.thumbnailUrl, thumbnailUrl) ||
                other.thumbnailUrl == thumbnailUrl) &&
            (identical(other.sizeBytes, sizeBytes) ||
                other.sizeBytes == sizeBytes) &&
            (identical(other.createdAt, createdAt) ||
                other.createdAt == createdAt));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode => Object.hash(runtimeType, id, filename, contentType, url,
      thumbnailUrl, sizeBytes, createdAt);

  /// Create a copy of MediaAsset
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$MediaAssetImplCopyWith<_$MediaAssetImpl> get copyWith =>
      __$$MediaAssetImplCopyWithImpl<_$MediaAssetImpl>(this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$MediaAssetImplToJson(
      this,
    );
  }
}

abstract class _MediaAsset implements MediaAsset {
  const factory _MediaAsset(
          {required final String id,
          required final String filename,
          @JsonKey(name: 'content_type') required final String contentType,
          required final String url,
          @JsonKey(name: 'thumbnail_url') final String? thumbnailUrl,
          @JsonKey(name: 'size_bytes') required final int sizeBytes,
          @JsonKey(name: 'created_at') required final String createdAt}) =
      _$MediaAssetImpl;

  factory _MediaAsset.fromJson(Map<String, dynamic> json) =
      _$MediaAssetImpl.fromJson;

  @override
  String get id;
  @override
  String get filename;
  @override
  @JsonKey(name: 'content_type')
  String get contentType;
  @override
  String get url;
  @override
  @JsonKey(name: 'thumbnail_url')
  String? get thumbnailUrl;
  @override
  @JsonKey(name: 'size_bytes')
  int get sizeBytes;
  @override
  @JsonKey(name: 'created_at')
  String get createdAt;

  /// Create a copy of MediaAsset
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$MediaAssetImplCopyWith<_$MediaAssetImpl> get copyWith =>
      throw _privateConstructorUsedError;
}

InitiateUploadRequest _$InitiateUploadRequestFromJson(
    Map<String, dynamic> json) {
  return _InitiateUploadRequest.fromJson(json);
}

/// @nodoc
mixin _$InitiateUploadRequest {
  String get filename => throw _privateConstructorUsedError;
  @JsonKey(name: 'content_type')
  String get contentType => throw _privateConstructorUsedError;
  @JsonKey(name: 'size_bytes')
  int get sizeBytes => throw _privateConstructorUsedError;

  /// Serializes this InitiateUploadRequest to a JSON map.
  Map<String, dynamic> toJson() => throw _privateConstructorUsedError;

  /// Create a copy of InitiateUploadRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  $InitiateUploadRequestCopyWith<InitiateUploadRequest> get copyWith =>
      throw _privateConstructorUsedError;
}

/// @nodoc
abstract class $InitiateUploadRequestCopyWith<$Res> {
  factory $InitiateUploadRequestCopyWith(InitiateUploadRequest value,
          $Res Function(InitiateUploadRequest) then) =
      _$InitiateUploadRequestCopyWithImpl<$Res, InitiateUploadRequest>;
  @useResult
  $Res call(
      {String filename,
      @JsonKey(name: 'content_type') String contentType,
      @JsonKey(name: 'size_bytes') int sizeBytes});
}

/// @nodoc
class _$InitiateUploadRequestCopyWithImpl<$Res,
        $Val extends InitiateUploadRequest>
    implements $InitiateUploadRequestCopyWith<$Res> {
  _$InitiateUploadRequestCopyWithImpl(this._value, this._then);

  // ignore: unused_field
  final $Val _value;
  // ignore: unused_field
  final $Res Function($Val) _then;

  /// Create a copy of InitiateUploadRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? filename = null,
    Object? contentType = null,
    Object? sizeBytes = null,
  }) {
    return _then(_value.copyWith(
      filename: null == filename
          ? _value.filename
          : filename // ignore: cast_nullable_to_non_nullable
              as String,
      contentType: null == contentType
          ? _value.contentType
          : contentType // ignore: cast_nullable_to_non_nullable
              as String,
      sizeBytes: null == sizeBytes
          ? _value.sizeBytes
          : sizeBytes // ignore: cast_nullable_to_non_nullable
              as int,
    ) as $Val);
  }
}

/// @nodoc
abstract class _$$InitiateUploadRequestImplCopyWith<$Res>
    implements $InitiateUploadRequestCopyWith<$Res> {
  factory _$$InitiateUploadRequestImplCopyWith(
          _$InitiateUploadRequestImpl value,
          $Res Function(_$InitiateUploadRequestImpl) then) =
      __$$InitiateUploadRequestImplCopyWithImpl<$Res>;
  @override
  @useResult
  $Res call(
      {String filename,
      @JsonKey(name: 'content_type') String contentType,
      @JsonKey(name: 'size_bytes') int sizeBytes});
}

/// @nodoc
class __$$InitiateUploadRequestImplCopyWithImpl<$Res>
    extends _$InitiateUploadRequestCopyWithImpl<$Res,
        _$InitiateUploadRequestImpl>
    implements _$$InitiateUploadRequestImplCopyWith<$Res> {
  __$$InitiateUploadRequestImplCopyWithImpl(_$InitiateUploadRequestImpl _value,
      $Res Function(_$InitiateUploadRequestImpl) _then)
      : super(_value, _then);

  /// Create a copy of InitiateUploadRequest
  /// with the given fields replaced by the non-null parameter values.
  @pragma('vm:prefer-inline')
  @override
  $Res call({
    Object? filename = null,
    Object? contentType = null,
    Object? sizeBytes = null,
  }) {
    return _then(_$InitiateUploadRequestImpl(
      filename: null == filename
          ? _value.filename
          : filename // ignore: cast_nullable_to_non_nullable
              as String,
      contentType: null == contentType
          ? _value.contentType
          : contentType // ignore: cast_nullable_to_non_nullable
              as String,
      sizeBytes: null == sizeBytes
          ? _value.sizeBytes
          : sizeBytes // ignore: cast_nullable_to_non_nullable
              as int,
    ));
  }
}

/// @nodoc
@JsonSerializable()
class _$InitiateUploadRequestImpl implements _InitiateUploadRequest {
  const _$InitiateUploadRequestImpl(
      {required this.filename,
      @JsonKey(name: 'content_type') required this.contentType,
      @JsonKey(name: 'size_bytes') required this.sizeBytes});

  factory _$InitiateUploadRequestImpl.fromJson(Map<String, dynamic> json) =>
      _$$InitiateUploadRequestImplFromJson(json);

  @override
  final String filename;
  @override
  @JsonKey(name: 'content_type')
  final String contentType;
  @override
  @JsonKey(name: 'size_bytes')
  final int sizeBytes;

  @override
  String toString() {
    return 'InitiateUploadRequest(filename: $filename, contentType: $contentType, sizeBytes: $sizeBytes)';
  }

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        (other.runtimeType == runtimeType &&
            other is _$InitiateUploadRequestImpl &&
            (identical(other.filename, filename) ||
                other.filename == filename) &&
            (identical(other.contentType, contentType) ||
                other.contentType == contentType) &&
            (identical(other.sizeBytes, sizeBytes) ||
                other.sizeBytes == sizeBytes));
  }

  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  int get hashCode =>
      Object.hash(runtimeType, filename, contentType, sizeBytes);

  /// Create a copy of InitiateUploadRequest
  /// with the given fields replaced by the non-null parameter values.
  @JsonKey(includeFromJson: false, includeToJson: false)
  @override
  @pragma('vm:prefer-inline')
  _$$InitiateUploadRequestImplCopyWith<_$InitiateUploadRequestImpl>
      get copyWith => __$$InitiateUploadRequestImplCopyWithImpl<
          _$InitiateUploadRequestImpl>(this, _$identity);

  @override
  Map<String, dynamic> toJson() {
    return _$$InitiateUploadRequestImplToJson(
      this,
    );
  }
}

abstract class _InitiateUploadRequest implements InitiateUploadRequest {
  const factory _InitiateUploadRequest(
          {required final String filename,
          @JsonKey(name: 'content_type') required final String contentType,
          @JsonKey(name: 'size_bytes') required final int sizeBytes}) =
      _$InitiateUploadRequestImpl;

  factory _InitiateUploadRequest.fromJson(Map<String, dynamic> json) =
      _$InitiateUploadRequestImpl.fromJson;

  @override
  String get filename;
  @override
  @JsonKey(name: 'content_type')
  String get contentType;
  @override
  @JsonKey(name: 'size_bytes')
  int get sizeBytes;

  /// Create a copy of InitiateUploadRequest
  /// with the given fields replaced by the non-null parameter values.
  @override
  @JsonKey(includeFromJson: false, includeToJson: false)
  _$$InitiateUploadRequestImplCopyWith<_$InitiateUploadRequestImpl>
      get copyWith => throw _privateConstructorUsedError;
}
