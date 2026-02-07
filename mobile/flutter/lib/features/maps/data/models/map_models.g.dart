// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'map_models.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_$MapRouteImpl _$$MapRouteImplFromJson(Map<String, dynamic> json) =>
    _$MapRouteImpl(
      id: json['id'] as String,
      name: json['name'] as String,
      waypoints: _waypointsFromJson(json['waypoints'] as List),
      distanceMeters: (json['distance_meters'] as num?)?.toDouble() ?? 0.0,
      createdAt: json['created_at'] as String?,
    );

Map<String, dynamic> _$$MapRouteImplToJson(_$MapRouteImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'name': instance.name,
      'waypoints': _waypointsToJson(instance.waypoints),
      'distance_meters': instance.distanceMeters,
      'created_at': instance.createdAt,
    };

_$PointOfInterestImpl _$$PointOfInterestImplFromJson(
        Map<String, dynamic> json) =>
    _$PointOfInterestImpl(
      id: json['id'] as String,
      name: json['name'] as String,
      type: json['type'] as String,
      latitude: (json['latitude'] as num).toDouble(),
      longitude: (json['longitude'] as num).toDouble(),
    );

Map<String, dynamic> _$$PointOfInterestImplToJson(
        _$PointOfInterestImpl instance) =>
    <String, dynamic>{
      'id': instance.id,
      'name': instance.name,
      'type': instance.type,
      'latitude': instance.latitude,
      'longitude': instance.longitude,
    };

_$GeoPointImpl _$$GeoPointImplFromJson(Map<String, dynamic> json) =>
    _$GeoPointImpl(
      latitude: (json['latitude'] as num).toDouble(),
      longitude: (json['longitude'] as num).toDouble(),
    );

Map<String, dynamic> _$$GeoPointImplToJson(_$GeoPointImpl instance) =>
    <String, dynamic>{
      'latitude': instance.latitude,
      'longitude': instance.longitude,
    };

_$GeoFenceResultImpl _$$GeoFenceResultImplFromJson(Map<String, dynamic> json) =>
    _$GeoFenceResultImpl(
      inside: json['inside'] as bool,
      distanceToEdge: (json['distance_to_edge'] as num?)?.toDouble() ?? 0.0,
    );

Map<String, dynamic> _$$GeoFenceResultImplToJson(
        _$GeoFenceResultImpl instance) =>
    <String, dynamic>{
      'inside': instance.inside,
      'distance_to_edge': instance.distanceToEdge,
    };
