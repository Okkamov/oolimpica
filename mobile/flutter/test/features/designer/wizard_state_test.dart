import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/designer/data/models/wizard_state.dart';

void main() {
  group('WizardState', () {
    test('initial state has correct defaults', () {
      final state = WizardState();

      expect(state.currentStep, 0);
      expect(state.sportId, isNull);
      expect(state.sportName, isNull);
      expect(state.name, isEmpty);
      expect(state.description, isEmpty);
      expect(state.activityType, 'Individual');
      expect(state.openness, 'Open');
      expect(state.locality, 'Local');
      expect(state.startTime, isNull);
      expect(state.endTime, isNull);
      expect(state.isUnlimited, isFalse);
      expect(state.dataSources, isEmpty);
      expect(state.scoringConfig, isEmpty);
      expect(state.additionalSettings, isEmpty);
    });

    test('totalSteps is 10', () {
      expect(WizardState.totalSteps, 10);
    });

    test('stepLabels has 10 entries', () {
      expect(WizardState.stepLabels.length, 10);
    });

    group('copyWith', () {
      test('copies all fields', () {
        final start = DateTime(2026, 3, 1);
        final end = DateTime(2026, 4, 1);
        final state = WizardState().copyWith(
          currentStep: 5,
          sportId: 'running',
          sportName: 'Running',
          name: 'Morning Run',
          description: 'A nice run',
          activityType: 'Group',
          openness: 'Closed',
          locality: 'Global',
          startTime: start,
          endTime: end,
          isUnlimited: true,
          dataSources: ['GPS'],
          scoringConfig: {'Time': 1.0},
          additionalSettings: {'Fee': '10'},
        );

        expect(state.currentStep, 5);
        expect(state.sportId, 'running');
        expect(state.sportName, 'Running');
        expect(state.name, 'Morning Run');
        expect(state.description, 'A nice run');
        expect(state.activityType, 'Group');
        expect(state.openness, 'Closed');
        expect(state.locality, 'Global');
        expect(state.startTime, start);
        expect(state.endTime, end);
        expect(state.isUnlimited, isTrue);
        expect(state.dataSources, ['GPS']);
        expect(state.scoringConfig, {'Time': 1.0});
        expect(state.additionalSettings, {'Fee': '10'});
      });

      test('can clear nullable fields', () {
        final state = WizardState(
          sportId: 'running',
          sportName: 'Running',
          startTime: DateTime(2026, 1, 1),
          endTime: DateTime(2026, 2, 1),
        );

        final cleared = state.copyWith(
          clearSportId: true,
          clearSportName: true,
          clearStartTime: true,
          clearEndTime: true,
        );

        expect(cleared.sportId, isNull);
        expect(cleared.sportName, isNull);
        expect(cleared.startTime, isNull);
        expect(cleared.endTime, isNull);
      });

      test('preserves unchanged fields', () {
        final state = WizardState(name: 'Run', sportId: 'running');
        final updated = state.copyWith(name: 'Walk');

        expect(updated.name, 'Walk');
        expect(updated.sportId, 'running'); // unchanged
      });
    });

    group('isStepValid', () {
      test('step 0 — sport: requires sportId', () {
        expect(WizardState().isStepValid(0), isFalse);
        expect(WizardState(sportId: 'running').isStepValid(0), isTrue);
        expect(WizardState(sportId: '').isStepValid(0), isFalse);
      });

      test('step 1 — basic info: requires name', () {
        expect(WizardState().isStepValid(1), isFalse);
        expect(WizardState(name: 'Run').isStepValid(1), isTrue);
        expect(WizardState(name: '   ').isStepValid(1), isFalse);
      });

      test('step 2 — type: requires Individual or Group', () {
        expect(WizardState(activityType: 'Individual').isStepValid(2), isTrue);
        expect(WizardState(activityType: 'Group').isStepValid(2), isTrue);
        expect(WizardState(activityType: 'other').isStepValid(2), isFalse);
      });

      test('step 3 — openness: requires Open, Closed, or Limited', () {
        expect(WizardState(openness: 'Open').isStepValid(3), isTrue);
        expect(WizardState(openness: 'Closed').isStepValid(3), isTrue);
        expect(WizardState(openness: 'Limited').isStepValid(3), isTrue);
        expect(WizardState(openness: 'other').isStepValid(3), isFalse);
      });

      test('step 4 — locality: requires Local or Global', () {
        expect(WizardState(locality: 'Local').isStepValid(4), isTrue);
        expect(WizardState(locality: 'Global').isStepValid(4), isTrue);
        expect(WizardState(locality: 'other').isStepValid(4), isFalse);
      });

      test('step 5 — time: requires unlimited or both dates', () {
        expect(WizardState().isStepValid(5), isFalse);
        expect(WizardState(isUnlimited: true).isStepValid(5), isTrue);
        expect(
          WizardState(
            startTime: DateTime(2026, 1, 1),
            endTime: DateTime(2026, 2, 1),
          ).isStepValid(5),
          isTrue,
        );
        expect(
          WizardState(startTime: DateTime(2026, 1, 1)).isStepValid(5),
          isFalse,
        );
        expect(
          WizardState(endTime: DateTime(2026, 2, 1)).isStepValid(5),
          isFalse,
        );
      });

      test('step 6 — data sources: requires at least one', () {
        expect(WizardState().isStepValid(6), isFalse);
        expect(WizardState(dataSources: ['GPS']).isStepValid(6), isTrue);
        expect(
          WizardState(dataSources: ['GPS', 'Sensor']).isStepValid(6),
          isTrue,
        );
      });

      test('step 7 — scoring: always valid (optional)', () {
        expect(WizardState().isStepValid(7), isTrue);
        expect(
          WizardState(scoringConfig: {'Time': 1.0}).isStepValid(7),
          isTrue,
        );
      });

      test('step 8 — additional: always valid (optional)', () {
        expect(WizardState().isStepValid(8), isTrue);
      });

      test('step 9 — review: valid only when all previous steps valid', () {
        // Missing multiple required fields
        expect(WizardState().isStepValid(9), isFalse);

        // All required fields set
        final valid = WizardState(
          sportId: 'running',
          name: 'Run',
          activityType: 'Individual',
          openness: 'Open',
          locality: 'Local',
          isUnlimited: true,
          dataSources: ['GPS'],
        );
        expect(valid.isStepValid(9), isTrue);
      });

      test('out-of-range step returns false', () {
        expect(WizardState().isStepValid(-1), isFalse);
        expect(WizardState().isStepValid(10), isFalse);
      });
    });

    group('navigation helpers', () {
      test('currentStep navigates via copyWith', () {
        final state = WizardState();
        final next = state.copyWith(currentStep: 3);
        expect(next.currentStep, 3);
      });

      test('currentStep stays within bounds when set', () {
        final state = WizardState().copyWith(currentStep: 9);
        expect(state.currentStep, 9);
      });
    });
  });
}
