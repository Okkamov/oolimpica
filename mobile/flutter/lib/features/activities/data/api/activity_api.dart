import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';

final activityApiProvider = Provider<ActivityApi>((ref) {
  return ActivityApi(ref.read(apiClientProvider));
});

class ActivityApi {
  ActivityApi(this._dio);
  final Dio _dio;

  Future<List<ActivityDefinition>> listActivities(
    ActivityFilter filter,
  ) async {
    try {
      final queryParams = <String, dynamic>{};
      if (filter.sportId != null) queryParams['sport_id'] = filter.sportId;
      if (filter.activityType != null) {
        queryParams['activity_type'] = filter.activityType;
      }
      if (filter.state != null) queryParams['state'] = filter.state;
      queryParams['limit'] = filter.limit;
      queryParams['offset'] = filter.offset;

      final response = await _dio.get<List<dynamic>>(
        '/activities',
        queryParameters: queryParams,
      );
      return (response.data ?? [])
          .cast<Map<String, dynamic>>()
          .map(ActivityDefinition.fromJson)
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<ActivityDefinition> getActivity(String activityId) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/activities/$activityId',
      );
      return ActivityDefinition.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<ActivityDefinition> createActivity(
    CreateActivityRequest request,
  ) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/activities',
        data: request.toJson(),
      );
      return ActivityDefinition.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<ActivityDefinition> publishActivity(String activityId) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/activities/$activityId/publish',
      );
      return ActivityDefinition.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<ActivityDefinition> deprecateActivity(String activityId) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/activities/$activityId/deprecate',
      );
      return ActivityDefinition.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<ActivityInstance> createInstance(String activityId) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/activities/$activityId/instances',
      );
      return ActivityInstance.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<ActivityInstance> transitionInstance({
    required String activityId,
    required String instanceId,
    required TransitionRequest request,
  }) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/activities/$activityId/instances/$instanceId/transition',
        data: request.toJson(),
      );
      return ActivityInstance.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }
}
