import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/activities/data/api/activity_api.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';
import 'package:oolimpica/features/designer/data/models/wizard_state.dart';

// ---------------------------------------------------------------------------
// Provider
// ---------------------------------------------------------------------------

final wizardProvider =
    StateNotifierProvider.autoDispose<WizardNotifier, WizardState>((ref) {
  return WizardNotifier(ref.read(activityApiProvider));
});

// ---------------------------------------------------------------------------
// Notifier
// ---------------------------------------------------------------------------

class WizardNotifier extends StateNotifier<WizardState> {
  WizardNotifier(this._activityApi) : super(WizardState());

  final ActivityApi _activityApi;

  // ---- Navigation ----------------------------------------------------------

  void nextStep() {
    if (state.currentStep < WizardState.totalSteps - 1) {
      state = state.copyWith(currentStep: state.currentStep + 1);
    }
  }

  void previousStep() {
    if (state.currentStep > 0) {
      state = state.copyWith(currentStep: state.currentStep - 1);
    }
  }

  void goToStep(int step) {
    if (step >= 0 && step < WizardState.totalSteps) {
      state = state.copyWith(currentStep: step);
    }
  }

  // ---- Field updaters ------------------------------------------------------

  void updateSport({required String sportId, required String sportName}) {
    state = state.copyWith(sportId: sportId, sportName: sportName);
  }

  void updateName(String name) {
    state = state.copyWith(name: name);
  }

  void updateDescription(String description) {
    state = state.copyWith(description: description);
  }

  void updateActivityType(String activityType) {
    state = state.copyWith(activityType: activityType);
  }

  void updateOpenness(String openness) {
    state = state.copyWith(openness: openness);
  }

  void updateLocality(String locality) {
    state = state.copyWith(locality: locality);
  }

  void updateStartTime(DateTime? dateTime) {
    if (dateTime == null) {
      state = state.copyWith(clearStartTime: true);
    } else {
      state = state.copyWith(startTime: dateTime);
    }
  }

  void updateEndTime(DateTime? dateTime) {
    if (dateTime == null) {
      state = state.copyWith(clearEndTime: true);
    } else {
      state = state.copyWith(endTime: dateTime);
    }
  }

  void updateIsUnlimited(bool unlimited) {
    state = state.copyWith(isUnlimited: unlimited);
  }

  void toggleDataSource(String source) {
    final current = List<String>.from(state.dataSources);
    if (current.contains(source)) {
      current.remove(source);
    } else {
      current.add(source);
    }
    state = state.copyWith(dataSources: current);
  }

  void updateScoringConfig(Map<String, dynamic> config) {
    state = state.copyWith(scoringConfig: config);
  }

  void updateAdditionalSettings(Map<String, dynamic> settings) {
    state = state.copyWith(additionalSettings: settings);
  }

  // ---- Submit --------------------------------------------------------------

  /// Creates the activity definition then immediately publishes it.
  ///
  /// Returns the published [ActivityDefinition] on success.
  Future<ActivityDefinition> submit() async {
    final created = await _activityApi.createActivity(
      CreateActivityRequest(
        name: state.name.trim(),
        sportId: state.sportId!,
        description: state.description.trim(),
        activityType: state.activityType.toLowerCase(),
        openness: state.openness.toLowerCase(),
        locality: state.locality.toLowerCase(),
        timeConstraint: _buildTimeConstraint(),
        roles: const [],
        scoring: _buildScoringConfig(),
        additionalSettings: state.additionalSettings,
      ),
    );
    final published = await _activityApi.publishActivity(created.id);
    return published;
  }

  Map<String, dynamic>? _buildTimeConstraint() {
    if (state.isUnlimited) {
      return {'type': 'unbounded'};
    }

    if (state.startTime != null && state.endTime != null) {
      return {
        'type': 'bounded',
        'start': state.startTime!.toUtc().toIso8601String(),
        'end': state.endTime!.toUtc().toIso8601String(),
      };
    }

    return null;
  }

  Map<String, dynamic>? _buildScoringConfig() {
    if (state.scoringConfig.isEmpty) {
      return null;
    }

    final parameters = state.scoringConfig.entries.map((entry) {
      final weightValue = entry.value;
      final weight = weightValue is num
          ? weightValue.toDouble()
          : double.tryParse(weightValue.toString()) ?? 1.0;

      return {
        'name': entry.key,
        'param_type': 'custom',
        'weight': weight,
      };
    }).toList();

    return {
      'parameters': parameters,
      'formula': null,
      'dsl_code': null,
      'rank_order': 'asc',
    };
  }

  // ---- Reset ---------------------------------------------------------------

  void reset() {
    state = WizardState();
  }
}
