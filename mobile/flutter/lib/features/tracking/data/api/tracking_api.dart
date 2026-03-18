import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/tracking/data/models/tracking_comparison_models.dart';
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
      return TrackingSession.fromJson(_normalizeSession(response.data!));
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
      return TrackingSession.fromJson(_normalizeSession(response.data!));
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
      return TrackingSession.fromJson(_normalizeSession(response.data!));
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<RouteSectionComparisonContext> getSectionContext(
    String activityInstanceId,
  ) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/tracking/instances/$activityInstanceId/section-context',
      );
      return RouteSectionComparisonContext.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<RouteSectionComparisonResult> compareSection({
    required String activityInstanceId,
    required String startCheckpointId,
    required String endCheckpointId,
  }) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/tracking/instances/$activityInstanceId/section-comparison',
        queryParameters: {
          'start_checkpoint_id': startCheckpointId,
          'end_checkpoint_id': endCheckpointId,
        },
      );
      return RouteSectionComparisonResult.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Map<String, dynamic> _normalizeSession(Map<String, dynamic> json) {
    final completedAt = json['completed_at'];
    final explicitState = json['state']?.toString();

    return {
      'id': json['id'],
      'activity_instance_id': json['activity_instance_id'],
      'state': explicitState ?? (completedAt == null ? 'active' : 'completed'),
      'point_count': json['point_count'] ?? 0,
      'distance': json['distance'] ?? json['total_distance_meters'] ?? 0.0,
      'duration':
          ((json['duration'] ?? json['total_duration_seconds'] ?? 0) as num)
              .round(),
      'created_at': json['created_at'] ?? json['started_at'],
      'updated_at':
          json['updated_at'] ?? completedAt ?? json['started_at'] ?? json['created_at'],
    };
  }
}
