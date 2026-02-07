import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/social/data/api/social_api.dart';
import 'package:oolimpica/features/social/data/models/social_models.dart';

final communityProvider =
    FutureProvider.family<Community, String>((ref, id) async {
  final api = ref.read(socialApiProvider);
  return api.getCommunity(id);
});

class CommunityDetailScreen extends ConsumerStatefulWidget {
  const CommunityDetailScreen({super.key, required this.communityId});
  final String communityId;

  @override
  ConsumerState<CommunityDetailScreen> createState() =>
      _CommunityDetailScreenState();
}

class _CommunityDetailScreenState
    extends ConsumerState<CommunityDetailScreen> {
  bool _isMember = false;
  bool _actionInProgress = false;

  Future<void> _toggleMembership() async {
    setState(() => _actionInProgress = true);
    try {
      final api = ref.read(socialApiProvider);
      if (_isMember) {
        await api.removeMember(
          communityId: widget.communityId,
          userId: 'me',
        );
      } else {
        await api.addMember(
          communityId: widget.communityId,
          userId: 'me',
        );
      }
      setState(() => _isMember = !_isMember);
      ref.invalidate(communityProvider(widget.communityId));
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Error: $e')),
        );
      }
    } finally {
      if (mounted) setState(() => _actionInProgress = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final communityAsync = ref.watch(communityProvider(widget.communityId));
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(title: const Text('Community')),
      body: communityAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (e, _) => Center(child: Text('Error: $e')),
        data: (community) => ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Card(
              child: Padding(
                padding: const EdgeInsets.all(20),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      community.name,
                      style: theme.textTheme.headlineSmall,
                    ),
                    const SizedBox(height: 8),
                    Text(
                      community.description,
                      style: theme.textTheme.bodyMedium,
                    ),
                    const SizedBox(height: 16),
                    Row(
                      children: [
                        Icon(
                          Icons.people,
                          size: 20,
                          color: theme.colorScheme.primary,
                        ),
                        const SizedBox(width: 6),
                        Text(
                          '${community.memberCount} members',
                          style: theme.textTheme.bodySmall,
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 16),
            SizedBox(
              width: double.infinity,
              child: ElevatedButton.icon(
                onPressed: _actionInProgress ? null : _toggleMembership,
                icon: _actionInProgress
                    ? const SizedBox(
                        width: 18,
                        height: 18,
                        child: CircularProgressIndicator(strokeWidth: 2),
                      )
                    : Icon(_isMember ? Icons.exit_to_app : Icons.group_add),
                label: Text(_isMember ? 'Leave Community' : 'Join Community'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
