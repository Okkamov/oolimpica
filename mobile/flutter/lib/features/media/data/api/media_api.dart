import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/media/data/models/media_models.dart';

final mediaApiProvider = Provider<MediaApi>((ref) {
  return MediaApi(ref.read(apiClientProvider));
});

class MediaApi {
  MediaApi(this._dio);
  final Dio _dio;

  Future<MediaAsset> initiateUpload(InitiateUploadRequest request) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/media/upload',
        data: {
          'original_filename': request.filename,
          'mime_type': request.contentType,
          'size_bytes': request.sizeBytes,
        },
      );
      return MediaAsset.fromJson(_normalizeAsset(response.data!));
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<MediaAsset> getAsset(String id) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/media/$id',
      );
      return MediaAsset.fromJson(_normalizeAsset(response.data!));
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<List<MediaAsset>> listAssets({int limit = 20, int offset = 0}) async {
    try {
      final response = await _dio.get<List<dynamic>>(
        '/media',
        queryParameters: {'limit': limit},
      );
      return (response.data ?? [])
          .cast<Map<String, dynamic>>()
          .map(_normalizeAsset)
          .map(MediaAsset.fromJson)
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Map<String, dynamic> _normalizeAsset(Map<String, dynamic> json) {
    final url = json['cdn_url']?.toString() ?? '';

    return {
      'id': json['id'],
      'filename': json['original_filename'],
      'content_type': json['mime_type'],
      'url': url,
      'thumbnail_url': url.isEmpty ? null : url,
      'size_bytes': json['size_bytes'],
      'created_at': json['created_at'],
    };
  }
}
