import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:oolimpica/features/designer/data/models/wizard_state.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 9 – Review & Publish.
///
/// Summary cards for each previous step with edit buttons.
class StepReview extends ConsumerWidget {
  const StepReview({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wizard = ref.watch(wizardProvider);
    final theme = Theme.of(context);
    final dateFormat = DateFormat.yMMMd();

    void goTo(int step) {
      ref.read(wizardProvider.notifier).goToStep(step);
    }

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Review',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('Review your activity before publishing',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 24),

          _ReviewCard(
            title: WizardState.stepLabels[0],
            value: wizard.sportName ?? wizard.sportId ?? 'Not selected',
            valid: wizard.isStepValid(0),
            onEdit: () => goTo(0),
          ),
          _ReviewCard(
            title: WizardState.stepLabels[1],
            value: wizard.name.isEmpty ? 'Not set' : wizard.name,
            valid: wizard.isStepValid(1),
            onEdit: () => goTo(1),
          ),
          _ReviewCard(
            title: WizardState.stepLabels[2],
            value: wizard.activityType,
            valid: wizard.isStepValid(2),
            onEdit: () => goTo(2),
          ),
          _ReviewCard(
            title: WizardState.stepLabels[3],
            value: wizard.openness,
            valid: wizard.isStepValid(3),
            onEdit: () => goTo(3),
          ),
          _ReviewCard(
            title: WizardState.stepLabels[4],
            value: wizard.locality,
            valid: wizard.isStepValid(4),
            onEdit: () => goTo(4),
          ),
          _ReviewCard(
            title: WizardState.stepLabels[5],
            value: wizard.isUnlimited
                ? 'Unlimited'
                : wizard.startTime != null && wizard.endTime != null
                    ? '${dateFormat.format(wizard.startTime!)} – '
                        '${dateFormat.format(wizard.endTime!)}'
                    : 'Not set',
            valid: wizard.isStepValid(5),
            onEdit: () => goTo(5),
          ),
          _ReviewCard(
            title: WizardState.stepLabels[6],
            value: wizard.dataSources.isEmpty
                ? 'None selected'
                : wizard.dataSources.join(', '),
            valid: wizard.isStepValid(6),
            onEdit: () => goTo(6),
          ),
          _ReviewCard(
            title: WizardState.stepLabels[7],
            value: wizard.scoringConfig.isEmpty
                ? 'None'
                : wizard.scoringConfig.entries
                    .map((e) => '${e.key}: ${e.value}')
                    .join(', '),
            valid: wizard.isStepValid(7),
            onEdit: () => goTo(7),
          ),
          _ReviewCard(
            title: WizardState.stepLabels[8],
            value: wizard.additionalSettings.isEmpty
                ? 'None'
                : wizard.additionalSettings.entries
                    .map((e) => '${e.key}: ${e.value}')
                    .join(', '),
            valid: wizard.isStepValid(8),
            onEdit: () => goTo(8),
          ),
        ],
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// Review Card
// ---------------------------------------------------------------------------

class _ReviewCard extends StatelessWidget {
  const _ReviewCard({
    required this.title,
    required this.value,
    required this.valid,
    required this.onEdit,
  });

  final String title;
  final String value;
  final bool valid;
  final VoidCallback onEdit;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Card(
      margin: const EdgeInsets.only(bottom: 8),
      child: ListTile(
        leading: Icon(
          valid ? Icons.check_circle : Icons.warning_amber_rounded,
          color: valid ? Colors.green : Colors.orange,
        ),
        title: Text(title,
            style: theme.textTheme.titleSmall
                ?.copyWith(fontWeight: FontWeight.w600),),
        subtitle: Text(value, maxLines: 2, overflow: TextOverflow.ellipsis),
        trailing: IconButton(
          icon: const Icon(Icons.edit_outlined),
          onPressed: onEdit,
        ),
      ),
    );
  }
}
