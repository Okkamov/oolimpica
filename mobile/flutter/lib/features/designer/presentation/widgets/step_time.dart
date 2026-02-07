import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 5 – Time Constraints.
///
/// Start / end date pickers and an "unlimited" toggle.
class StepTime extends ConsumerWidget {
  const StepTime({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wizard = ref.watch(wizardProvider);
    final theme = Theme.of(context);
    final dateFormat = DateFormat.yMMMd();

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Time Constraints',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('Set when the activity starts and ends',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 24),

          // Unlimited toggle
          SwitchListTile(
            title: const Text('Unlimited Duration'),
            subtitle: const Text('No time constraint for this activity'),
            value: wizard.isUnlimited,
            onChanged: (v) =>
                ref.read(wizardProvider.notifier).updateIsUnlimited(v),
          ),
          const SizedBox(height: 16),

          // Date pickers (hidden if unlimited)
          if (!wizard.isUnlimited) ...[
            // Start date
            ListTile(
              leading: const Icon(Icons.calendar_today),
              title: const Text('Start Date'),
              subtitle: Text(wizard.startTime != null
                  ? dateFormat.format(wizard.startTime!)
                  : 'Not set',),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => _pickDate(
                context: context,
                initial: wizard.startTime,
                onPicked: (d) =>
                    ref.read(wizardProvider.notifier).updateStartTime(d),
              ),
            ),
            const Divider(),

            // End date
            ListTile(
              leading: const Icon(Icons.event),
              title: const Text('End Date'),
              subtitle: Text(wizard.endTime != null
                  ? dateFormat.format(wizard.endTime!)
                  : 'Not set',),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => _pickDate(
                context: context,
                initial: wizard.endTime,
                onPicked: (d) =>
                    ref.read(wizardProvider.notifier).updateEndTime(d),
              ),
            ),
          ],
        ],
      ),
    );
  }

  Future<void> _pickDate({
    required BuildContext context,
    required DateTime? initial,
    required ValueChanged<DateTime> onPicked,
  }) async {
    final now = DateTime.now();
    final picked = await showDatePicker(
      context: context,
      initialDate: initial ?? now,
      firstDate: now,
      lastDate: DateTime(now.year + 5),
    );
    if (picked != null) onPicked(picked);
  }
}
