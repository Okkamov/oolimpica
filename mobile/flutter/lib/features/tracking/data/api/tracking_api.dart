import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/tracking/data/models/tracking_models.dart';

final trackingApiProvider = Provider<TrackingApi>((ref) {
  return TrackingApi(ref.read(apiClientProvider));
});

class TrackingApi {
  TrackingApi(this._dio);
  final Dio _dio;

  Future<TrackingSession> startSession(CreateSessionRequest request) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/tracking/sessions',
        data: request.toJson(),
      );
      return TrackingSession.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<TrackingSession> getSession(String sessionId) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/tracking/sessions/$sessionId',
      );
      return TrackingSession.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<void> batchPoints(
    String sessionId,
    BatchPointsRequest request,
  ) async {
    try {
      await _dio.post<Map<String, dynamic>>(
        '/tracking/sessions/$sessionId/points',
        data: request.toJson(),
      );
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<TrackingSession> completeSession(String sessionId) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/tracking/sessions/$sessionId/complete',
      );
      return TrackingSession.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }
}
