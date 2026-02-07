import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 2 – Type & Structure.
///
/// Individual vs Group segmented button; team-size note when Group is selected.
class StepTypeStructure extends ConsumerWidget {
  const StepTypeStructure({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wizard = ref.watch(wizardProvider);
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Activity Type',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('Choose whether this is an individual or group activity',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 24),
          SizedBox(
            width: double.infinity,
            child: SegmentedButton<String>(
              segments: const [
                ButtonSegment(
                  value: 'Individual',
                  label: Text('Individual'),
                  icon: Icon(Icons.person),
                ),
                ButtonSegment(
                  value: 'Group',
                  label: Text('Group'),
                  icon: Icon(Icons.group),
                ),
              ],
              selected: {wizard.activityType},
              onSelectionChanged: (s) =>
                  ref.read(wizardProvider.notifier).updateActivityType(s.first),
            ),
          ),
          const SizedBox(height: 24),
          if (wizard.activityType == 'Group')
            Card(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Row(
                  children: [
                    Icon(Icons.info_outline,
                        color: theme.colorScheme.primary,),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Text(
                        'Group activities support teams and multiple participants. '
                        'Team size settings will be available after creation.',
                        style: theme.textTheme.bodyMedium,
                      ),
                    ),
                  ],
                ),
              ),
            ),
        ],
      ),
    );
  }
}
