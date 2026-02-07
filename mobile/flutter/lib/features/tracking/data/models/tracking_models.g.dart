// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'tracking_models.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_$TrackingSessionImpl _$$TrackingSessionImplFromJson(
        Map<String, dynamic> json) =>
    _$TrackingSessionImpl(
      id: json['id'] as String,
      activityInstanceId: json['activity_instance_id'] as String,
      state: $enumDecode(_$SessionStateEnumMap, json['state']),
      pointCount: (json['point_count'] as num?)?.toInt() ?? 0,
      distance: (json['distance'] as num?)?.toDouble() ?? 0.0,
      duration: (json['duration'] as num?)?.toInt() ?? 0,
      createdAt: json['created_at'] as String?,
      updatedAt: json['updated_at'] as String?,
    );

Map<String, dynamic> _$$TrackingSessionImplToJson(
        _$TrackingSessionImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'activity_instance_id': instance.activityInstanceId,
      'state': _$SessionStateEnumMap[instance.state]!,
      'point_count': instance.pointCount,
      'distance': instance.distance,
      'duration': instance.duration,
      'created_at': instance.createdAt,
      'updated_at': instance.updatedAt,
    };

const _$SessionStateEnumMap = {
  SessionState.active: 'active',
  SessionState.paused: 'paused',
  SessionState.completed: 'completed',
};

_$TrackingPointImpl _$$TrackingPointImplFromJson(Map<String, dynamic> json) =>
    _$TrackingPointImpl(
      timestamp: DateTime.parse(json['timestamp'] as String),
      latitude: (json['latitude'] as num).toDouble(),
      longitude: (json['longitude'] as num).toDouble(),
      altitude: (json['altitude'] as num?)?.toDouble(),
      speed: (json['speed'] as num?)?.toDouble(),
      heading: (json['heading'] as num?)?.toDouble(),
      accuracy: (json['accuracy'] as num?)?.toDouble(),
      heartRate: (json['heart_rate'] as num?)?.toInt(),
      cadence: (json['cadence'] as num?)?.toInt(),
      power: (json['power'] as num?)?.toInt(),
    );

Map<String, dynamic> _$$TrackingPointImplToJson(_$TrackingPointImpl instance) =>
    <String, dynamic>{
      'timestamp': instance.timestamp.toIso8601String(),
      'latitude': instance.latitude,
      'longitude': instance.longitude,
      'altitude': instance.altitude,
      'speed': instance.speed,
      'heading': instance.heading,
      'accuracy': instance.accuracy,
      'heart_rate': instance.heartRate,
      'cadence': instance.cadence,
      'power': instance.power,
    };

_$CreateSessionRequestImpl _$$CreateSessionRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$CreateSessionRequestImpl(
      activityInstanceId: json['activity_instance_id'] as String,
    );

Map<String, dynamic> _$$CreateSessionRequestImplToJson(
        _$CreateSessionRequestImpl instance) =>
    <String, dynamic>{
      'activity_instance_id': instance.activityInstanceId,
    };

_$BatchPointsRequestImpl _$$BatchPointsRequestImplFromJson(
        Map<String, dynamic> json) =>
    _$BatchPointsRequestImpl(
      points: (json['points'] as List<dynamic>)
          .map((e) => TrackingPoint.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$$BatchPointsRequestImplToJson(
        _$BatchPointsRequestImpl instance) =>
    <String, dynamic>{
      'points': instance.points.map((e) => e.toJson()).toList(),
    };
