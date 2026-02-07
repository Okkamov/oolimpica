import 'package:freezed_annotation/freezed_annotation.dart';

part 'tracking_models.freezed.dart';
part 'tracking_models.g.dart';

enum SessionState {
  @JsonValue('active')
  active,
  @JsonValue('paused')
  paused,
  @JsonValue('completed')
  completed,
}

@freezed
class TrackingSession with _$TrackingSession {
  const factory TrackingSession({
    required String id,
    @JsonKey(name: 'activity_instance_id') required String activityInstanceId,
    required SessionState state,
    @JsonKey(name: 'point_count') @Default(0) int pointCount,
    @Default(0.0) double distance,
    @Default(0) int duration,
    @JsonKey(name: 'created_at') String? createdAt,
    @JsonKey(name: 'updated_at') String? updatedAt,
  }) = _TrackingSession;

  factory TrackingSession.fromJson(Map<String, dynamic> json) =>
      _$TrackingSessionFromJson(json);
}

@freezed
class TrackingPoint with _$TrackingPoint {
  const factory TrackingPoint({
    required DateTime timestamp,
    required double latitude,
    required double longitude,
    double? altitude,
    double? speed,
    double? heading,
    double? accuracy,
    @JsonKey(name: 'heart_rate') int? heartRate,
    int? cadence,
    int? power,
  }) = _TrackingPoint;

  factory TrackingPoint.fromJson(Map<String, dynamic> json) =>
      _$TrackingPointFromJson(json);
}

@freezed
class CreateSessionRequest with _$CreateSessionRequest {
  const factory CreateSessionRequest({
    @JsonKey(name: 'activity_instance_id') required String activityInstanceId,
  }) = _CreateSessionRequest;

  factory CreateSessionRequest.fromJson(Map<String, dynamic> json) =>
      _$CreateSessionRequestFromJson(json);
}

@freezed
class BatchPointsRequest with _$BatchPointsRequest {
  @JsonSerializable(explicitToJson: true)
  const factory BatchPointsRequest({
    required List<TrackingPoint> points,
  }) = _BatchPointsRequest;

  factory BatchPointsRequest.fromJson(Map<String, dynamic> json) =>
      _$BatchPointsRequestFromJson(json);
}
