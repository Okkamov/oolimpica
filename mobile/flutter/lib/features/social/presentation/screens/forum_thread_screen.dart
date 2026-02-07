import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/social/data/api/social_api.dart';
import 'package:oolimpica/features/social/data/models/social_models.dart';

final threadProvider =
    FutureProvider.family<ForumThread, String>((ref, id) async {
  final api = ref.read(socialApiProvider);
  return api.getThread(id);
});

final postsProvider =
    AsyncNotifierProvider.family<PostsNotifier, List<ForumPost>, String>(
  PostsNotifier.new,
);

class PostsNotifier extends FamilyAsyncNotifier<List<ForumPost>, String> {
  @override
  Future<List<ForumPost>> build(String arg) async {
    final api = ref.read(socialApiProvider);
    return api.listPosts(arg);
  }

  Future<void> addPost(String body) async {
    final api = ref.read(socialApiProvider);
    final post = await api.createPost(threadId: arg, body: body);
    final current = state.valueOrNull ?? [];
    state = AsyncValue.data([...current, post]);
  }
}

class ForumThreadScreen extends ConsumerStatefulWidget {
  const ForumThreadScreen({super.key, required this.threadId});
  final String threadId;

  @override
  ConsumerState<ForumThreadScreen> createState() => _ForumThreadScreenState();
}

class _ForumThreadScreenState extends ConsumerState<ForumThreadScreen> {
  final _replyController = TextEditingController();
  bool _sending = false;

  @override
  void dispose() {
    _replyController.dispose();
    super.dispose();
  }

  Future<void> _sendReply() async {
    final text = _replyController.text.trim();
    if (text.isEmpty) return;
    setState(() => _sending = true);
    try {
      await ref.read(postsProvider(widget.threadId).notifier).addPost(text);
      _replyController.clear();
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Error: $e')),
        );
      }
    } finally {
      if (mounted) setState(() => _sending = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final threadAsync = ref.watch(threadProvider(widget.threadId));
    final postsAsync = ref.watch(postsProvider(widget.threadId));
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(
        title: threadAsync.whenOrNull(
              data: (t) => Text(t.title),
            ) ??
            const Text('Thread'),
      ),
      body: Column(
        children: [
          Expanded(
            child: postsAsync.when(
              loading: () =>
                  const Center(child: CircularProgressIndicator()),
              error: (e, _) => Center(child: Text('Error: $e')),
              data: (posts) {
                return ListView.builder(
                  padding: const EdgeInsets.all(16),
                  itemCount: posts.length + 1,
                  itemBuilder: (context, index) {
                    if (index == 0) {
                      return threadAsync.whenOrNull(
                            data: (thread) => Card(
                              margin: const EdgeInsets.only(bottom: 16),
                              child: Padding(
                                padding: const EdgeInsets.all(16),
                                child: Column(
                                  crossAxisAlignment:
                                      CrossAxisAlignment.start,
                                  children: [
                                    Text(
                                      thread.title,
                                      style:
                                          theme.textTheme.titleLarge,
                                    ),
                                    const SizedBox(height: 8),
                                    Text(
                                      thread.body,
                                      style:
                                          theme.textTheme.bodyMedium,
                                    ),
                                  ],
                                ),
                              ),
                            ),
                          ) ??
                          const SizedBox.shrink();
                    }
                    final post = posts[index - 1];
                    return _PostTile(post: post);
                  },
                );
              },
            ),
          ),
          _ReplyComposer(
            controller: _replyController,
            sending: _sending,
            onSend: _sendReply,
          ),
        ],
      ),
    );
  }
}

class _PostTile extends StatelessWidget {
  const _PostTile({required this.post});
  final ForumPost post;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          CircleAvatar(
            radius: 16,
            child: Text(
              post.authorId.isNotEmpty
                  ? post.authorId[0].toUpperCase()
                  : '?',
            ),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  post.authorId,
                  style: theme.textTheme.labelMedium?.copyWith(
                    fontWeight: FontWeight.bold,
                  ),
                ),
                const SizedBox(height: 4),
                Text(post.body, style: theme.textTheme.bodyMedium),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _ReplyComposer extends StatelessWidget {
  const _ReplyComposer({
    required this.controller,
    required this.sending,
    required this.onSend,
  });
  final TextEditingController controller;
  final bool sending;
  final VoidCallback onSend;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(8),
      decoration: BoxDecoration(
        color: Theme.of(context).colorScheme.surface,
        border: Border(
          top: BorderSide(
            color: Theme.of(context).dividerColor,
          ),
        ),
      ),
      child: SafeArea(
        child: Row(
          children: [
            Expanded(
              child: TextField(
                controller: controller,
                decoration: const InputDecoration(
                  hintText: 'Write a reply...',
                  border: OutlineInputBorder(),
                  contentPadding:
                      EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                ),
                maxLines: null,
                textInputAction: TextInputAction.send,
                onSubmitted: (_) => onSend(),
              ),
            ),
            const SizedBox(width: 8),
            IconButton(
              onPressed: sending ? null : onSend,
              icon: sending
                  ? const SizedBox(
                      width: 20,
                      height: 20,
                      child: CircularProgressIndicator(strokeWidth: 2),
                    )
                  : const Icon(Icons.send),
            ),
          ],
        ),
      ),
    );
  }
}
