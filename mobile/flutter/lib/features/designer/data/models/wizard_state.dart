/// Mutable wizard state for the 10-step Activity Designer.
///
/// NOT freezed — uses a regular Dart class with [copyWith] because the wizard
/// state is mutated step-by-step and freezed immutability adds unnecessary
/// overhead here.
class WizardState {
  WizardState({
    this.currentStep = 0,
    this.sportId,
    this.sportName,
    this.name = '',
    this.description = '',
    this.activityType = 'Individual',
    this.openness = 'Open',
    this.locality = 'Local',
    this.startTime,
    this.endTime,
    this.isUnlimited = false,
    this.dataSources = const [],
    this.scoringConfig = const {},
    this.additionalSettings = const {},
  });

  /// Current wizard step index (0–9).
  final int currentStep;

  /// Selected sport identifier.
  final String? sportId;

  /// Human-readable sport name shown in review.
  final String? sportName;

  /// Activity name entered by the user.
  final String name;

  /// Activity description.
  final String description;

  /// 'Individual' or 'Group'.
  final String activityType;

  /// 'Open', 'Closed', or 'Limited'.
  final String openness;

  /// 'Local' or 'Global'.
  final String locality;

  /// Optional start time for the activity.
  final DateTime? startTime;

  /// Optional end time for the activity.
  final DateTime? endTime;

  /// When true the activity has no time constraint.
  final bool isUnlimited;

  /// Data source tags – any of 'GPS', 'FileUpload', 'Sensor', 'Oracle'.
  final List<String> dataSources;

  /// Scoring parameter name → weight pairs.
  final Map<String, dynamic> scoringConfig;

  /// Free-form key → value additional settings (entry fee, min age, etc.).
  final Map<String, dynamic> additionalSettings;

  /// Total number of wizard steps.
  static const int totalSteps = 10;

  /// Labels for each step (used by the indicator and review screen).
  static const List<String> stepLabels = [
    'Sport',
    'Basic Info',
    'Type',
    'Openness',
    'Locality',
    'Time',
    'Data Sources',
    'Scoring',
    'Additional',
    'Review',
  ];

  // ---------------------------------------------------------------------------
  // Validation
  // ---------------------------------------------------------------------------

  /// Returns `true` when all required data for [step] has been provided.
  bool isStepValid(int step) {
    return switch (step) {
      0 => sportId != null && sportId!.isNotEmpty,
      1 => name.trim().isNotEmpty,
      2 => activityType == 'Individual' || activityType == 'Group',
      3 =>
        openness == 'Open' || openness == 'Closed' || openness == 'Limited',
      4 => locality == 'Local' || locality == 'Global',
      5 => isUnlimited || (startTime != null && endTime != null),
      6 => dataSources.isNotEmpty,
      7 => true, // scoring is optional
      8 => true, // additional settings are optional
      9 => _allPreviousStepsValid(),
      _ => false,
    };
  }

  bool _allPreviousStepsValid() {
    for (var i = 0; i < 9; i++) {
      if (!isStepValid(i)) return false;
    }
    return true;
  }

  // ---------------------------------------------------------------------------
  // copyWith
  // ---------------------------------------------------------------------------

  WizardState copyWith({
    int? currentStep,
    String? sportId,
    String? sportName,
    String? name,
    String? description,
    String? activityType,
    String? openness,
    String? locality,
    DateTime? startTime,
    DateTime? endTime,
    bool? isUnlimited,
    List<String>? dataSources,
    Map<String, dynamic>? scoringConfig,
    Map<String, dynamic>? additionalSettings,
    // Sentinel helpers to allow setting nullable fields to null.
    bool clearSportId = false,
    bool clearSportName = false,
    bool clearStartTime = false,
    bool clearEndTime = false,
  }) {
    return WizardState(
      currentStep: currentStep ?? this.currentStep,
      sportId: clearSportId ? null : (sportId ?? this.sportId),
      sportName: clearSportName ? null : (sportName ?? this.sportName),
      name: name ?? this.name,
      description: description ?? this.description,
      activityType: activityType ?? this.activityType,
      openness: openness ?? this.openness,
      locality: locality ?? this.locality,
      startTime: clearStartTime ? null : (startTime ?? this.startTime),
      endTime: clearEndTime ? null : (endTime ?? this.endTime),
      isUnlimited: isUnlimited ?? this.isUnlimited,
      dataSources: dataSources ?? this.dataSources,
      scoringConfig: scoringConfig ?? this.scoringConfig,
      additionalSettings: additionalSettings ?? this.additionalSettings,
    );
  }

  @override
  String toString() =>
      'WizardState(step=$currentStep, sport=$sportId, name=$name)';
}
