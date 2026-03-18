import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/activities/data/constants/activity_sports.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';

/// Step 0 – Sport Selection.
///
/// Shows a grid of sport cards. The user picks one to continue.
class StepSportSelection extends ConsumerStatefulWidget {
  const StepSportSelection({super.key});

  @override
  ConsumerState<StepSportSelection> createState() =>
      _StepSportSelectionState();
}

class _StepSportSelectionState extends ConsumerState<StepSportSelection> {
  final _searchController = TextEditingController();
  String _query = '';

  static final _sports = <_Sport>[
    _Sport(
      id: activitySports[0].id,
      name: activitySports[0].name,
      icon: Icons.directions_run,
    ),
    _Sport(
      id: activitySports[1].id,
      name: activitySports[1].name,
      icon: Icons.pedal_bike,
    ),
    _Sport(
      id: activitySports[2].id,
      name: activitySports[2].name,
      icon: Icons.pool,
    ),
    _Sport(
      id: activitySports[3].id,
      name: activitySports[3].name,
      icon: Icons.directions_walk,
    ),
    _Sport(
      id: activitySports[4].id,
      name: activitySports[4].name,
      icon: Icons.hiking,
    ),
    _Sport(
      id: activitySports[5].id,
      name: activitySports[5].name,
      icon: Icons.sports,
    ),
  ];

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  List<_Sport> get _filtered {
    if (_query.isEmpty) return _sports;
    final q = _query.toLowerCase();
    return _sports.where((s) => s.name.toLowerCase().contains(q)).toList();
  }

  @override
  Widget build(BuildContext context) {
    final wizard = ref.watch(wizardProvider);
    final theme = Theme.of(context);

    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Select a Sport',
              style: theme.textTheme.headlineSmall
                  ?.copyWith(fontWeight: FontWeight.bold),),
          const SizedBox(height: 4),
          Text('Choose the sport for your activity',
              style: theme.textTheme.bodyMedium?.copyWith(
                  color: theme.colorScheme.onSurface.withAlpha(153),),),
          const SizedBox(height: 16),

          // Search
          TextField(
            controller: _searchController,
            decoration: const InputDecoration(
              hintText: 'Search sports...',
              prefixIcon: Icon(Icons.search),
            ),
            onChanged: (v) => setState(() => _query = v),
          ),
          const SizedBox(height: 16),

          // Grid
          Expanded(
            child: GridView.builder(
              gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                crossAxisCount: 2,
                mainAxisSpacing: 12,
                crossAxisSpacing: 12,
                childAspectRatio: 1.3,
              ),
              itemCount: _filtered.length,
              itemBuilder: (context, index) {
                final sport = _filtered[index];
                final selected = wizard.sportId == sport.id;
                return _SportCard(
                  sport: sport,
                  selected: selected,
                  onTap: () {
                    ref
                        .read(wizardProvider.notifier)
                        .updateSport(sportId: sport.id, sportName: sport.name);
                  },
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// Private helpers
// ---------------------------------------------------------------------------

class _Sport {
  const _Sport({
    required this.id,
    required this.name,
    required this.icon,
  });
  final String id;
  final String name;
  final IconData icon;
}

class _SportCard extends StatelessWidget {
  const _SportCard({
    required this.sport,
    required this.selected,
    required this.onTap,
  });

  final _Sport sport;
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
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(12),
            border: selected
                ? Border.all(color: theme.colorScheme.primary, width: 2)
                : null,
          ),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(sport.icon,
                  size: 36,
                  color: selected
                      ? theme.colorScheme.primary
                      : theme.colorScheme.onSurface,),
              const SizedBox(height: 8),
              Text(sport.name,
                  style: theme.textTheme.titleSmall?.copyWith(
                    fontWeight:
                        selected ? FontWeight.bold : FontWeight.normal,
                  ),),
            ],
          ),
        ),
      ),
    );
  }
}
