import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 4 – Locality.
///
/// Local vs Global toggle with a note about regions.
class StepLocality extends ConsumerWidget {
  const StepLocality({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wizard = ref.watch(wizardProvider);
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Locality',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('Define the geographic scope of this activity',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 24),
          SizedBox(
            width: double.infinity,
            child: SegmentedButton<String>(
              segments: const [
                ButtonSegment(
                  value: 'Local',
                  label: Text('Local'),
                  icon: Icon(Icons.location_on_outlined),
                ),
                ButtonSegment(
                  value: 'Global',
                  label: Text('Global'),
                  icon: Icon(Icons.public),
                ),
              ],
              selected: {wizard.locality},
              onSelectionChanged: (s) =>
                  ref.read(wizardProvider.notifier).updateLocality(s.first),
            ),
          ),
          const SizedBox(height: 24),
          if (wizard.locality == 'Local')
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
                        'Local activities are restricted to a specific '
                        'region. Region selection will be available '
                        'after creation.',
                        style: theme.textTheme.bodyMedium,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          if (wizard.locality == 'Global')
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
                        'Global activities are accessible to participants '
                        'worldwide.',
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
