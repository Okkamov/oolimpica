import 'dart:async';
import 'dart:math' as math;

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/tracking/data/api/tracking_api.dart';
import 'package:oolimpica/features/tracking/data/models/tracking_models.dart';
import 'package:oolimpica/features/tracking/data/repositories/gps_service.dart';

/// How many points to buffer before sending a batch to the API.
const int kBatchSize = 10;

/// Stats computed from the local point buffer.
class TrackingStats {
  const TrackingStats({
    this.distance = 0.0,
    this.duration = Duration.zero,
    this.currentSpeed = 0.0,
    this.avgSpeed = 0.0,
    this.maxSpeed = 0.0,
    this.pointCount = 0,
  });

  final double distance; // meters
  final Duration duration;
  final double currentSpeed; // m/s
  final double avgSpeed; // m/s
  final double maxSpeed; // m/s
  final int pointCount;
}

/// Tracking session state managed by Riverpod.
enum TrackingStatus { idle, active, paused, completed }

class TrackingState {
  const TrackingState({
    this.status = TrackingStatus.idle,
    this.session,
    this.stats = const TrackingStats(),
    this.error,
  });

  final TrackingStatus status;
  final TrackingSession? session;
  final TrackingStats stats;
  final String? error;

  TrackingState copyWith({
    TrackingStatus? status,
    TrackingSession? session,
    TrackingStats? stats,
    String? error,
  }) {
    return TrackingState(
      status: status ?? this.status,
      session: session ?? this.session,
      stats: stats ?? this.stats,
      error: error,
    );
  }
}

final trackingRepositoryProvider = Provider<TrackingRepository>((ref) {
  return TrackingRepository(
    api: ref.read(trackingApiProvider),
    gpsService: ref.read(gpsServiceProvider),
  );
});

final trackingStateProvider =
    StateNotifierProvider<TrackingNotifier, TrackingState>((ref) {
  return TrackingNotifier(ref.read(trackingRepositoryProvider));
});

class TrackingNotifier extends StateNotifier<TrackingState> {
  TrackingNotifier(this._repository) : super(const TrackingState());

  final TrackingRepository _repository;
  StreamSubscription<TrackingPoint>? _gpsSubscription;
  Timer? _timer;
  DateTime? _startTime;
  DateTime? _pauseTime;
  Duration _pausedDuration = Duration.zero;

  Future<void> startSession(String activityInstanceId) async {
    try {
      final session = await _repository.startSession(activityInstanceId);
      _startTime = DateTime.now();
      _pausedDuration = Duration.zero;
      state = state.copyWith(
        status: TrackingStatus.active,
        session: session,
        stats: const TrackingStats(),
      );
      _startGpsTracking();
      _startTimer();
    } catch (e) {
      state = state.copyWith(error: e.toString());
    }
  }

  void pause() {
    _gpsSubscription?.pause();
    _timer?.cancel();
    _pauseTime = DateTime.now();
    state = state.copyWith(status: TrackingStatus.paused);
  }

  void resume() {
    if (_pauseTime != null) {
      _pausedDuration += DateTime.now().difference(_pauseTime!);
      _pauseTime = null;
    }
    _gpsSubscription?.resume();
    _startTimer();
    state = state.copyWith(status: TrackingStatus.active);
  }

  Future<TrackingSession?> stop() async {
    await _gpsSubscription?.cancel();
    _gpsSubscription = null;
    _timer?.cancel();
    _timer = null;

    try {
      // Flush any remaining buffered points.
      await _repository.flushBuffer();
      final session = await _repository.completeSession(state.session!.id);
      state = state.copyWith(
        status: TrackingStatus.completed,
        session: session,
      );
      return session;
    } catch (e) {
      state = state.copyWith(error: e.toString());
      return null;
    }
  }

  void _startGpsTracking() {
    _gpsSubscription = _repository.trackingPointStream().listen((point) {
      _repository.addPoint(point);
      final stats = _repository.computeStats(_elapsed);
      state = state.copyWith(stats: stats);
    });
  }

  void _startTimer() {
    _timer?.cancel();
    _timer = Timer.periodic(const Duration(seconds: 1), (_) {
      final stats = _repository.computeStats(_elapsed);
      state = state.copyWith(stats: stats);
    });
  }

  Duration get _elapsed {
    if (_startTime == null) return Duration.zero;
    final now = state.status == TrackingStatus.paused
        ? _pauseTime ?? DateTime.now()
        : DateTime.now();
    return now.difference(_startTime!) - _pausedDuration;
  }

  @override
  void dispose() {
    _gpsSubscription?.cancel();
    _timer?.cancel();
    super.dispose();
  }
}

class TrackingRepository {
  TrackingRepository({
    required TrackingApi api,
    required GpsService gpsService,
  })  : _api = api,
        _gpsService = gpsService;

  final TrackingApi _api;
  final GpsService _gpsService;

  final List<TrackingPoint> _pointBuffer = [];
  final List<TrackingPoint> _allPoints = [];
  String? _activeSessionId;

  Future<TrackingSession> startSession(String activityInstanceId) async {
    _pointBuffer.clear();
    _allPoints.clear();
    final session = await _api.startSession(
      CreateSessionRequest(activityInstanceId: activityInstanceId),
    );
    _activeSessionId = session.id;
    return session;
  }

  Stream<TrackingPoint> trackingPointStream() {
    return _gpsService.positionStream();
  }

  void addPoint(TrackingPoint point) {
    _allPoints.add(point);
    _pointBuffer.add(point);
    if (_pointBuffer.length >= kBatchSize) {
      unawaited(_sendBatch());
    }
  }

  Future<void> flushBuffer() async {
    if (_pointBuffer.isNotEmpty) {
      await _sendBatch();
    }
  }

  Future<void> _sendBatch() async {
    if (_activeSessionId == null || _pointBuffer.isEmpty) return;
    final points = List<TrackingPoint>.from(_pointBuffer);
    _pointBuffer.clear();
    try {
      await _api.batchPoints(
        _activeSessionId!,
        BatchPointsRequest(points: points),
      );
    } catch (_) {
      // Re-add points to buffer on failure so they can be retried.
      _pointBuffer.insertAll(0, points);
    }
  }

  Future<TrackingSession> completeSession(String sessionId) async {
    final session = await _api.completeSession(sessionId);
    _activeSessionId = null;
    return session;
  }

  TrackingStats computeStats(Duration elapsed) {
    if (_allPoints.isEmpty) {
      return TrackingStats(duration: elapsed);
    }

    double totalDistance = 0;
    double maxSpeed = 0;

    for (int i = 1; i < _allPoints.length; i++) {
      totalDistance += _haversineDistance(
        _allPoints[i - 1].latitude,
        _allPoints[i - 1].longitude,
        _allPoints[i].latitude,
        _allPoints[i].longitude,
      );
      final speed = _allPoints[i].speed ?? 0;
      if (speed > maxSpeed) maxSpeed = speed;
    }

    final currentSpeed = _allPoints.last.speed ?? 0;
    final avgSpeed =
        elapsed.inSeconds > 0 ? totalDistance / elapsed.inSeconds : 0.0;

    return TrackingStats(
      distance: totalDistance,
      duration: elapsed,
      currentSpeed: currentSpeed,
      avgSpeed: avgSpeed,
      maxSpeed: maxSpeed,
      pointCount: _allPoints.length,
    );
  }

  /// Haversine formula to compute distance between two lat/lng points in meters.
  static double _haversineDistance(
    double lat1,
    double lon1,
    double lat2,
    double lon2,
  ) {
    const earthRadius = 6371000.0; // meters
    final dLat = _toRadians(lat2 - lat1);
    final dLon = _toRadians(lon2 - lon1);
    final a = math.sin(dLat / 2) * math.sin(dLat / 2) +
        math.cos(_toRadians(lat1)) *
            math.cos(_toRadians(lat2)) *
            math.sin(dLon / 2) *
            math.sin(dLon / 2);
    final c = 2 * math.atan2(math.sqrt(a), math.sqrt(1 - a));
    return earthRadius * c;
  }

  static double _toRadians(double degrees) => degrees * math.pi / 180;
}
