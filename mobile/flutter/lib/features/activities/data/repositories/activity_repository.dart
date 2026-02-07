import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/activities/data/api/activity_api.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';

// ---------------------------------------------------------------------------
// Repository
// ---------------------------------------------------------------------------

final activityRepositoryProvider = Provider<ActivityRepository>((ref) {
  return ActivityRepository(api: ref.read(activityApiProvider));
});

class ActivityRepository {
  ActivityRepository({required ActivityApi api}) : _api = api;
  final ActivityApi _api;

  Future<List<ActivityDefinition>> listActivities(
    ActivityFilter filter,
  ) =>
      _api.listActivities(filter);

  Future<ActivityDefinition> getActivity(String id) => _api.getActivity(id);

  Future<ActivityDefinition> createActivity(
    CreateActivityRequest request,
  ) =>
      _api.createActivity(request);

  Future<ActivityDefinition> publishActivity(String id) =>
      _api.publishActivity(id);

  Future<ActivityDefinition> deprecateActivity(String id) =>
      _api.deprecateActivity(id);

  Future<ActivityInstance> createInstance(String activityId) =>
      _api.createInstance(activityId);

  Future<ActivityInstance> transitionInstance({
    required String activityId,
    required String instanceId,
    required TransitionRequest request,
  }) =>
      _api.transitionInstance(
        activityId: activityId,
        instanceId: instanceId,
        request: request,
      );
}

// ---------------------------------------------------------------------------
// Providers
// ---------------------------------------------------------------------------

/// Paginated activity list. Accepts an [ActivityFilter] via the family key.
final activityListProvider = FutureProvider.autoDispose
    .family<List<ActivityDefinition>, ActivityFilter>((ref, filter) {
  final repo = ref.watch(activityRepositoryProvider);
  return repo.listActivities(filter);
});

/// Single activity detail by id.
final activityDetailProvider =
    FutureProvider.autoDispose.family<ActivityDefinition, String>((ref, id) {
  final repo = ref.watch(activityRepositoryProvider);
  return repo.getActivity(id);
});
