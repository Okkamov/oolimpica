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
        '/media/initiate',
        data: request.toJson(),
      );
      return MediaAsset.fromJson(response.data!);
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
      return MediaAsset.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<List<MediaAsset>> listAssets({int limit = 20, int offset = 0}) async {
    try {
      final response = await _dio.get<List<dynamic>>(
        '/media',
        queryParameters: {'limit': limit, 'offset': offset},
      );
      return (response.data ?? [])
          .cast<Map<String, dynamic>>()
          .map(MediaAsset.fromJson)
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }
}
