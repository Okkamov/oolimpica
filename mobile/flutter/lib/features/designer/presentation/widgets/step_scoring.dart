import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 7 – Scoring Configuration.
///
/// Lets the user add parameter name + weight input pairs.
class StepScoring extends ConsumerStatefulWidget {
  const StepScoring({super.key});

  @override
  ConsumerState<StepScoring> createState() => _StepScoringState();
}

class _StepScoringState extends ConsumerState<StepScoring> {
  final List<_ScoringEntry> _entries = [];

  @override
  void initState() {
    super.initState();
    final config = ref.read(wizardProvider).scoringConfig;
    for (final entry in config.entries) {
      _entries.add(_ScoringEntry(
        nameController: TextEditingController(text: entry.key),
        weightController:
            TextEditingController(text: entry.value?.toString() ?? ''),
      ),);
    }
  }

  @override
  void dispose() {
    for (final e in _entries) {
      e.nameController.dispose();
      e.weightController.dispose();
    }
    super.dispose();
  }

  void _addEntry() {
    setState(() {
      _entries.add(_ScoringEntry(
        nameController: TextEditingController(),
        weightController: TextEditingController(),
      ),);
    });
  }

  void _removeEntry(int index) {
    _entries[index].nameController.dispose();
    _entries[index].weightController.dispose();
    setState(() => _entries.removeAt(index));
    _sync();
  }

  void _sync() {
    final config = <String, dynamic>{};
    for (final e in _entries) {
      final name = e.nameController.text.trim();
      final weight = double.tryParse(e.weightController.text.trim()) ?? 0;
      if (name.isNotEmpty) config[name] = weight;
    }
    ref.read(wizardProvider.notifier).updateScoringConfig(config);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Scoring',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('Define scoring parameters (optional)',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 24),
          for (var i = 0; i < _entries.length; i++) ...[
            Row(
              children: [
                Expanded(
                  flex: 3,
                  child: TextField(
                    controller: _entries[i].nameController,
                    decoration: const InputDecoration(
                      labelText: 'Parameter',
                      hintText: 'e.g. Time',
                    ),
                    onChanged: (_) => _sync(),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  flex: 2,
                  child: TextField(
                    controller: _entries[i].weightController,
                    decoration: const InputDecoration(
                      labelText: 'Weight',
                      hintText: '1.0',
                    ),
                    keyboardType:
                        const TextInputType.numberWithOptions(decimal: true),
                    onChanged: (_) => _sync(),
                  ),
                ),
                IconButton(
                  icon: const Icon(Icons.remove_circle_outline),
                  onPressed: () => _removeEntry(i),
                ),
              ],
            ),
            const SizedBox(height: 12),
          ],
          TextButton.icon(
            onPressed: _addEntry,
            icon: const Icon(Icons.add),
            label: const Text('Add Parameter'),
          ),
        ],
      ),
    );
  }
}

class _ScoringEntry {
  _ScoringEntry({
    required this.nameController,
    required this.weightController,
  });
  final TextEditingController nameController;
  final TextEditingController weightController;
}
