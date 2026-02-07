import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 3 – Openness.
///
/// Open / Closed / Limited radio buttons with eligibility note.
class StepOpenness extends ConsumerWidget {
  const StepOpenness({super.key});

  static const _options = <_OpennessOption>[
    _OpennessOption(
      value: 'Open',
      title: 'Open',
      subtitle: 'Anyone can join this activity',
      icon: Icons.public,
    ),
    _OpennessOption(
      value: 'Closed',
      title: 'Closed',
      subtitle: 'Only invited participants can join',
      icon: Icons.lock_outline,
    ),
    _OpennessOption(
      value: 'Limited',
      title: 'Limited',
      subtitle: 'Open with eligibility requirements',
      icon: Icons.verified_user_outlined,
    ),
  ];

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wizard = ref.watch(wizardProvider);
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Openness',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('Who can participate in this activity?',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 24),
          ..._options.map((opt) => Padding(
                padding: const EdgeInsets.only(bottom: 12),
                child: _OpennessCard(
                  option: opt,
                  selected: wizard.openness == opt.value,
                  onTap: () => ref
                      .read(wizardProvider.notifier)
                      .updateOpenness(opt.value),
                ),
              ),),
          if (wizard.openness == 'Limited') ...[
            const SizedBox(height: 8),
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
                        'You can configure eligibility criteria '
                        '(age, region, level) after publishing.',
                        style: theme.textTheme.bodyMedium,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ],
        ],
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// Private helpers
// ---------------------------------------------------------------------------

class _OpennessOption {
  const _OpennessOption({
    required this.value,
    required this.title,
    required this.subtitle,
    required this.icon,
  });
  final String value;
  final String title;
  final String subtitle;
  final IconData icon;
}

class _OpennessCard extends StatelessWidget {
  const _OpennessCard({
    required this.option,
    required this.selected,
    required this.onTap,
  });

  final _OpennessOption option;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Material(
      borderRadius: BorderRadius.circular(12),
      color: selected
          ? theme.colorScheme.primaryContainer
          : theme.colorScheme.surfaceContainerLow,
      child: InkWell(
        borderRadius: BorderRadius.circular(12),
        onTap: onTap,
        child: Container(
          padding: const EdgeInsets.all(16),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(12),
            border: selected
                ? Border.all(color: theme.colorScheme.primary, width: 2)
                : null,
          ),
          child: Row(
            children: [
              Icon(option.icon,
                  color: selected
                      ? theme.colorScheme.primary
                      : theme.colorScheme.onSurface,),
              const SizedBox(width: 16),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(option.title,
                        style: theme.textTheme.titleMedium?.copyWith(
                            fontWeight: FontWeight.w600,),),
                    const SizedBox(height: 2),
                    Text(option.subtitle,
                        style: theme.textTheme.bodySmall?.copyWith(
                            color: theme.colorScheme.onSurface
                                .withAlpha(153),),),
                  ],
                ),
              ),
              if (selected)
                Icon(Icons.check_circle, color: theme.colorScheme.primary),
            ],
          ),
        ),
      ),
    );
  }
}
