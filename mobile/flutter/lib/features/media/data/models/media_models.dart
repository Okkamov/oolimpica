import 'package:freezed_annotation/freezed_annotation.dart';

part 'media_models.freezed.dart';
part 'media_models.g.dart';

@freezed
class MediaAsset with _$MediaAsset {
  const factory MediaAsset({
    required String id,
    required String filename,
    @JsonKey(name: 'content_type') required String contentType,
    required String url,
    @JsonKey(name: 'thumbnail_url') String? thumbnailUrl,
    @JsonKey(name: 'size_bytes') required int sizeBytes,
    @JsonKey(name: 'created_at') required String createdAt,
  }) = _MediaAsset;

  factory MediaAsset.fromJson(Map<String, dynamic> json) =>
      _$MediaAssetFromJson(json);
}

@freezed
class InitiateUploadRequest with _$InitiateUploadRequest {
  const factory InitiateUploadRequest({
    required String filename,
    @JsonKey(name: 'content_type') required String contentType,
    @JsonKey(name: 'size_bytes') required int sizeBytes,
  }) = _InitiateUploadRequest;

  factory InitiateUploadRequest.fromJson(Map<String, dynamic> json) =>
      _$InitiateUploadRequestFromJson(json);
}
