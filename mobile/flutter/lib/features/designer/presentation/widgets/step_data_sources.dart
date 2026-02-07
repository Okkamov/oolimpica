import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 6 – Data Sources.
///
/// Checkboxes for GPS, File Upload, Sensor, Oracle.
class StepDataSources extends ConsumerWidget {
  const StepDataSources({super.key});

  static const _sources = <_DataSource>[
    _DataSource(
      key: 'GPS',
      label: 'GPS Tracking',
      subtitle: 'Track location via device GPS',
      icon: Icons.gps_fixed,
    ),
    _DataSource(
      key: 'FileUpload',
      label: 'File Upload',
      subtitle: 'Upload activity files (GPX, FIT, etc.)',
      icon: Icons.upload_file,
    ),
    _DataSource(
      key: 'Sensor',
      label: 'Sensor',
      subtitle: 'External sensors (heart-rate, power, etc.)',
      icon: Icons.sensors,
    ),
    _DataSource(
      key: 'Oracle',
      label: 'Oracle',
      subtitle: 'Manual result entry by an official',
      icon: Icons.person_pin,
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
          Text('Data Sources',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('How will results be captured?',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 24),
          ..._sources.map((src) => CheckboxListTile(
                secondary: Icon(src.icon),
                title: Text(src.label),
                subtitle: Text(src.subtitle),
                value: wizard.dataSources.contains(src.key),
                onChanged: (_) => ref
                    .read(wizardProvider.notifier)
                    .toggleDataSource(src.key),
              ),),
        ],
      ),
    );
  }
}

class _DataSource {
  const _DataSource({
    required this.key,
    required this.label,
    required this.subtitle,
    required this.icon,
  });
  final String key;
  final String label;
  final String subtitle;
  final IconData icon;
}
