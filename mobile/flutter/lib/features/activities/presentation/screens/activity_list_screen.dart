import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:oolimpica/core/theme/app_colors.dart';
import 'package:oolimpica/features/activities/data/constants/activity_sports.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';
import 'package:oolimpica/features/activities/data/repositories/activity_repository.dart';
import 'package:shimmer/shimmer.dart';

// ---------------------------------------------------------------------------
// Local state providers
// ---------------------------------------------------------------------------

final _searchQueryProvider = StateProvider.autoDispose<String>((ref) => '');

final _sportFilterProvider =
    StateProvider.autoDispose<String?>((ref) => null);

final _typeFilterProvider =
    StateProvider.autoDispose<String?>((ref) => null);

final _stateFilterProvider =
    StateProvider.autoDispose<String?>((ref) => null);

final _offsetProvider = StateProvider.autoDispose<int>((ref) => 0);

const _pageSize = 20;

final _currentFilterProvider = Provider.autoDispose<ActivityFilter>((ref) {
  final sport = ref.watch(_sportFilterProvider);
  final type = ref.watch(_typeFilterProvider);
  final state = ref.watch(_stateFilterProvider);
  final offset = ref.watch(_offsetProvider);
  return ActivityFilter(
    sportId: sport,
    activityType: type,
    state: state,
    limit: _pageSize,
    offset: offset,
  );
});

final _accumulatedActivitiesProvider =
    StateProvider.autoDispose<List<ActivityDefinition>>((ref) => []);

// ---------------------------------------------------------------------------
// Screen
// ---------------------------------------------------------------------------

class ActivityListScreen extends ConsumerStatefulWidget {
  const ActivityListScreen({super.key});

  @override
  ConsumerState<ActivityListScreen> createState() =>
      _ActivityListScreenState();
}

class _ActivityListScreenState extends ConsumerState<ActivityListScreen> {
  final _scrollController = ScrollController();
  bool _hasMore = true;
  bool _loadingMore = false;

  @override
  void initState() {
    super.initState();
    _scrollController.addListener(_onScroll);
  }

  @override
  void dispose() {
    _scrollController.dispose();
    super.dispose();
  }

  void _onScroll() {
    if (!_hasMore || _loadingMore) return;
    if (_scrollController.position.pixels >=
        _scrollController.position.maxScrollExtent - 200) {
      _loadNextPage();
    }
  }

  Future<void> _loadNextPage() async {
    setState(() => _loadingMore = true);
    final currentOffset = ref.read(_offsetProvider);
    ref.read(_offsetProvider.notifier).state = currentOffset + _pageSize;
    // The provider rebuild will pick up the new offset.
    setState(() => _loadingMore = false);
  }

  Future<void> _refresh() async {
    ref.read(_offsetProvider.notifier).state = 0;
    ref.read(_accumulatedActivitiesProvider.notifier).state = [];
    setState(() {
      _hasMore = true;
      _loadingMore = false;
    });
    ref.invalidate(activityListProvider);
  }

  void _resetPagingState() {
    ref.read(_offsetProvider.notifier).state = 0;
    ref.read(_accumulatedActivitiesProvider.notifier).state = [];
    setState(() {
      _hasMore = true;
      _loadingMore = false;
    });
  }

  void _setSportFilter(String? value) {
    ref.read(_sportFilterProvider.notifier).state = value;
    _resetPagingState();
  }

  void _setTypeFilter(String? value) {
    ref.read(_typeFilterProvider.notifier).state = value;
    _resetPagingState();
  }

  void _setStateFilter(String? value) {
    ref.read(_stateFilterProvider.notifier).state = value;
    _resetPagingState();
  }

  @override
  Widget build(BuildContext context) {
    final filter = ref.watch(_currentFilterProvider);
    final asyncActivities = ref.watch(activityListProvider(filter));
    final searchQuery = ref.watch(_searchQueryProvider);

    // Accumulate pages
    asyncActivities.whenData((list) {
      if (filter.offset == 0) {
        Future.microtask(() {
          if (mounted) {
            ref.read(_accumulatedActivitiesProvider.notifier).state = list;
          }
        });
      } else {
        Future.microtask(() {
          if (mounted) {
            final current = ref.read(_accumulatedActivitiesProvider);
            final ids = current.map((e) => e.id).toSet();
            final newItems = list.where((e) => !ids.contains(e.id)).toList();
            ref.read(_accumulatedActivitiesProvider.notifier).state = [
              ...current,
              ...newItems,
            ];
          }
        });
      }
      _hasMore = list.length >= _pageSize;
    });

    final allActivities = ref.watch(_accumulatedActivitiesProvider);
    final displayed = searchQuery.isEmpty
        ? allActivities
        : allActivities
            .where(
              (a) =>
                  a.name.toLowerCase().contains(searchQuery.toLowerCase()),
            )
            .toList();

    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(
        title: const Text('Activities'),
        actions: [
          IconButton(
            icon: const Icon(Icons.add),
            tooltip: 'Create Activity',
            onPressed: () => context.go('/activities/create'),
          ),
        ],
      ),
      body: Column(
        children: [
          // Search bar
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 4),
            child: TextField(
              decoration: const InputDecoration(
                hintText: 'Search activities...',
                prefixIcon: Icon(Icons.search),
              ),
              onChanged: (v) =>
                  ref.read(_searchQueryProvider.notifier).state = v,
            ),
          ),
          // Filter chips
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
            child: Row(
              children: [
                _FilterChip(
                  label: 'Sport',
                  value: ref.watch(_sportFilterProvider),
                  options: activitySports
                      .map(
                        (sport) => FilterOption(
                          value: sport.id,
                          label: sport.name,
                        ),
                      )
                      .toList(),
                  onSelected: _setSportFilter,
                ),
                const SizedBox(width: 8),
                _FilterChip(
                  label: 'Type',
                  value: ref.watch(_typeFilterProvider),
                  options: const [
                    FilterOption(value: 'individual', label: 'Individual'),
                    FilterOption(value: 'group', label: 'Group'),
                  ],
                  onSelected: _setTypeFilter,
                ),
                const SizedBox(width: 8),
                _FilterChip(
                  label: 'State',
                  value: ref.watch(_stateFilterProvider),
                  options: const [
                    FilterOption(value: 'draft', label: 'Draft'),
                    FilterOption(value: 'published', label: 'Published'),
                    FilterOption(value: 'deprecated', label: 'Deprecated'),
                  ],
                  onSelected: _setStateFilter,
                ),
              ],
            ),
          ),
          const SizedBox(height: 4),
          // Content
          Expanded(
            child: asyncActivities.when(
              loading: () => filter.offset == 0
                  ? const _ShimmerList()
                  : _buildList(displayed, theme),
              error: (e, _) => Center(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      Icons.error_outline,
                      size: 48,
                      color: theme.colorScheme.error,
                    ),
                    const SizedBox(height: 12),
                    Text(
                      'Failed to load activities',
                      style: theme.textTheme.titleMedium,
                    ),
                    const SizedBox(height: 8),
                    FilledButton.tonal(
                      onPressed: _refresh,
                      child: const Text('Retry'),
                    ),
                  ],
                ),
              ),
              data: (_) {
                if (displayed.isEmpty) {
                  return Center(
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Icon(
                          Icons.emoji_events_outlined,
                          size: 64,
                          color: theme.colorScheme.onSurface
                              .withValues(alpha: 0.3),
                        ),
                        const SizedBox(height: 16),
                        Text(
                          'No activities found',
                          style: theme.textTheme.titleMedium,
                        ),
                        const SizedBox(height: 8),
                        Text(
                          'Create your first activity to get started',
                          style: theme.textTheme.bodyMedium?.copyWith(
                            color: AppColors.textSecondaryLight,
                          ),
                        ),
                      ],
                    ),
                  );
                }
                return RefreshIndicator(
                  onRefresh: _refresh,
                  child: _buildList(displayed, theme),
                );
              },
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildList(List<ActivityDefinition> items, ThemeData theme) {
    return ListView.builder(
      controller: _scrollController,
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
      itemCount: items.length + (_loadingMore ? 1 : 0),
      itemBuilder: (context, index) {
        if (index >= items.length) {
          return const Padding(
            padding: EdgeInsets.all(16),
            child: Center(child: CircularProgressIndicator()),
          );
        }
        return _ActivityCard(activity: items[index]);
      },
    );
  }
}

// ---------------------------------------------------------------------------
// Activity Card
// ---------------------------------------------------------------------------

class _ActivityCard extends StatelessWidget {
  const _ActivityCard({required this.activity});
  final ActivityDefinition activity;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Card(
      margin: const EdgeInsets.only(bottom: 12),
      child: InkWell(
        borderRadius: BorderRadius.circular(12),
        onTap: () => context.go('/activities/${activity.id}'),
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Expanded(
                    child: Text(
                      activity.name,
                      style: theme.textTheme.titleMedium
                          ?.copyWith(fontWeight: FontWeight.w600),
                    ),
                  ),
                  _StateBadge(state: activity.state),
                ],
              ),
              if (activity.description != null &&
                  activity.description!.isNotEmpty) ...[
                const SizedBox(height: 8),
                Text(
                  activity.description!,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: theme.textTheme.bodyMedium?.copyWith(
                    color: AppColors.textSecondaryLight,
                  ),
                ),
              ],
              const SizedBox(height: 12),
              Wrap(
                spacing: 8,
                runSpacing: 4,
                children: [
                  _BadgeChip(
                    icon: Icons.category_outlined,
                    label: activity.activityType,
                  ),
                  _BadgeChip(
                    icon: Icons.lock_open_outlined,
                    label: activity.openness,
                  ),
                  _BadgeChip(
                    icon: Icons.place_outlined,
                    label: activity.locality,
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

class _StateBadge extends StatelessWidget {
  const _StateBadge({required this.state});
  final String state;

  @override
  Widget build(BuildContext context) {
    final (color, bg) = switch (state.toLowerCase()) {
      'draft' => (
        AppColors.warning,
        AppColors.warning.withValues(alpha: 0.12),
      ),
      'published' => (
        AppColors.success,
        AppColors.success.withValues(alpha: 0.12),
      ),
      'deprecated' => (
        AppColors.textSecondaryLight,
        AppColors.textSecondaryLight.withValues(alpha: 0.12),
      ),
      _ => (
        AppColors.info,
        AppColors.info.withValues(alpha: 0.12),
      ),
    };
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(20),
      ),
      child: Text(
        state[0].toUpperCase() + state.substring(1),
        style: TextStyle(
          color: color,
          fontSize: 12,
          fontWeight: FontWeight.w600,
        ),
      ),
    );
  }
}

class _BadgeChip extends StatelessWidget {
  const _BadgeChip({required this.icon, required this.label});
  final IconData icon;
  final String label;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
        color: theme.colorScheme.primaryContainer.withValues(alpha: 0.3),
        borderRadius: BorderRadius.circular(8),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: 14, color: theme.colorScheme.primary),
          const SizedBox(width: 4),
          Text(
            label,
            style: TextStyle(
              fontSize: 12,
              color: theme.colorScheme.primary,
              fontWeight: FontWeight.w500,
            ),
          ),
        ],
      ),
    );
  }
}

class _FilterChip extends StatelessWidget {
  const _FilterChip({
    required this.label,
    required this.value,
    required this.options,
    required this.onSelected,
  });
  final String label;
  final String? value;
  final List<FilterOption> options;
  final ValueChanged<String?> onSelected;

  @override
  Widget build(BuildContext context) {
    return PopupMenuButton<String?>(
      onSelected: onSelected,
      itemBuilder: (_) => [
        const PopupMenuItem(value: null, child: Text('All')),
        ...options.map(
          (o) => PopupMenuItem(
            value: o.value,
            child: Text(o.label),
          ),
        ),
      ],
      child: Chip(
        label: Text(
          value != null
              ? '$label: ${options.firstWhere((o) => o.value == value).label}'
              : label,
        ),
        deleteIcon: value != null ? const Icon(Icons.close, size: 16) : null,
        onDeleted: value != null ? () => onSelected(null) : null,
        avatar: const Icon(Icons.filter_list, size: 16),
      ),
    );
  }
}

class FilterOption {
  const FilterOption({
    required this.value,
    required this.label,
  });

  final String value;
  final String label;
}

class _ShimmerList extends StatelessWidget {
  const _ShimmerList();

  @override
  Widget build(BuildContext context) {
    return Shimmer.fromColors(
      baseColor: Colors.grey.shade300,
      highlightColor: Colors.grey.shade100,
      child: ListView.builder(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
        itemCount: 5,
        itemBuilder: (_, __) => Padding(
          padding: const EdgeInsets.only(bottom: 12),
          child: Container(
            height: 120,
            decoration: BoxDecoration(
              color: Colors.white,
              borderRadius: BorderRadius.circular(12),
            ),
          ),
        ),
      ),
    );
  }
}
