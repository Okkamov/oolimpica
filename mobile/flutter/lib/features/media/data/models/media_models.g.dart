// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'media_models.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_$MediaAssetImpl _$$MediaAssetImplFromJson(Map<String, dynamic> json) =>
    _$MediaAssetImpl(
      id: json['id'] as String,
      filename: json['filename'] as String,
      contentType: json['content_type'] as String,
      url: json['url'] as String,
      thumbnailUrl: json['thumbnail_url'] as String?,
      sizeBytes: (json['size_bytes'] as num).toInt(),
      createdAt: json['created_at'] as String,
    );

Map<String, dynamic> _$$MediaAssetImplToJson(_$MediaAssetImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'filename': instance.filename,
      'content_type': instance.contentType,
      'url': instance.url,
      'thumbnail_url': instance.thumbnailUrl,
      'size_bytes': instance.sizeBytes,
      'created_at': instance.createdAt,
    };

_$InitiateUploadRequestImpl _$$InitiateUploadRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$InitiateUploadRequestImpl(
      filename: json['filename'] as String,
      contentType: json['content_type'] as String,
      sizeBytes: (json['size_bytes'] as num).toInt(),
    );

Map<String, dynamic> _$$InitiateUploadRequestImplToJson(
        _$InitiateUploadRequestImpl instance) =>
    <String, dynamic>{
      'filename': instance.filename,
      'content_type': instance.contentType,
      'size_bytes': instance.sizeBytes,
    };
