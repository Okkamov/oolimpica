import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 8 – Additional Settings.
///
/// Free-form key-value pairs (entry fee, min age, equipment, etc.).
class StepAdditional extends ConsumerStatefulWidget {
  const StepAdditional({super.key});

  @override
  ConsumerState<StepAdditional> createState() => _StepAdditionalState();
}

class _StepAdditionalState extends ConsumerState<StepAdditional> {
  final List<_KVEntry> _entries = [];

  @override
  void initState() {
    super.initState();
    final settings = ref.read(wizardProvider).additionalSettings;
    for (final entry in settings.entries) {
      _entries.add(_KVEntry(
        keyController: TextEditingController(text: entry.key),
        valueController:
            TextEditingController(text: entry.value?.toString() ?? ''),
      ),);
    }
  }

  @override
  void dispose() {
    for (final e in _entries) {
      e.keyController.dispose();
      e.valueController.dispose();
    }
    super.dispose();
  }

  void _addEntry() {
    setState(() {
      _entries.add(_KVEntry(
        keyController: TextEditingController(),
        valueController: TextEditingController(),
      ),);
    });
  }

  void _removeEntry(int index) {
    _entries[index].keyController.dispose();
    _entries[index].valueController.dispose();
    setState(() => _entries.removeAt(index));
    _sync();
  }

  void _sync() {
    final settings = <String, dynamic>{};
    for (final e in _entries) {
      final key = e.keyController.text.trim();
      final value = e.valueController.text.trim();
      if (key.isNotEmpty) settings[key] = value;
    }
    ref.read(wizardProvider.notifier).updateAdditionalSettings(settings);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Additional Settings',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('Add extra settings as key-value pairs (optional)',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 24),
          for (var i = 0; i < _entries.length; i++) ...[
            Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: _entries[i].keyController,
                    decoration: const InputDecoration(
                      labelText: 'Key',
                      hintText: 'e.g. Entry Fee',
                    ),
                    onChanged: (_) => _sync(),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: TextField(
                    controller: _entries[i].valueController,
                    decoration: const InputDecoration(
                      labelText: 'Value',
                      hintText: 'e.g. \$10',
                    ),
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
            label: const Text('Add Setting'),
          ),
        ],
      ),
    );
  }
}

class _KVEntry {
  _KVEntry({
    required this.keyController,
    required this.valueController,
  });
  final TextEditingController keyController;
  final TextEditingController valueController;
}
