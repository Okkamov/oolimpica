import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/features/support/data/api/support_api.dart';
import 'package:oolimpica/features/support/data/models/support_models.dart';

final _ticketDetailProvider =
    FutureProvider.family<Ticket, String>((ref, id) async {
  final api = ref.read(supportApiProvider);
  return api.getTicket(id);
});

class TicketDetailScreen extends ConsumerStatefulWidget {
  const TicketDetailScreen({super.key, required this.ticketId});
  final String ticketId;

  @override
  ConsumerState<TicketDetailScreen> createState() => _TicketDetailScreenState();
}

class _TicketDetailScreenState extends ConsumerState<TicketDetailScreen> {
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
      await ref.read(supportApiProvider).replyToTicket(widget.ticketId, text);
      _replyController.clear();
      ref.invalidate(_ticketDetailProvider(widget.ticketId));
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Failed to send reply: $e')),
        );
      }
    } finally {
      if (mounted) setState(() => _sending = false);
    }
  }

  Future<void> _closeTicket() async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Close Ticket'),
        content: const Text('Are you sure you want to close this ticket?'),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Close'),
          ),
        ],
      ),
    );
    if (confirmed == true) {
      try {
        await ref.read(supportApiProvider).closeTicket(widget.ticketId);
        ref.invalidate(_ticketDetailProvider(widget.ticketId));
      } catch (e) {
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(content: Text('Failed to close ticket: $e')),
          );
        }
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final ticketAsync = ref.watch(_ticketDetailProvider(widget.ticketId));
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(
        title: const Text('Ticket Details'),
        actions: [
          ticketAsync.whenOrNull(
                data: (ticket) => ticket.status != 'closed'
                    ? IconButton(
                        icon: const Icon(Icons.close),
                        tooltip: 'Close ticket',
                        onPressed: _closeTicket,
                      )
                    : null,
              ) ??
              const SizedBox.shrink(),
        ],
      ),
      body: ticketAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (error, _) => Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.error_outline, size: 48, color: theme.colorScheme.error),
              const SizedBox(height: 16),
              Text('Failed to load ticket', style: theme.textTheme.titleMedium),
              const SizedBox(height: 8),
              FilledButton(
                onPressed: () =>
                    ref.invalidate(_ticketDetailProvider(widget.ticketId)),
                child: const Text('Retry'),
              ),
            ],
          ),
        ),
        data: (ticket) => Column(
          children: [
            _TicketHeader(ticket: ticket),
            const Divider(height: 1),
            Expanded(
              child: Center(
                child: Text(
                  'Message thread',
                  style: theme.textTheme.bodyMedium?.copyWith(
                    color: theme.colorScheme.onSurface.withAlpha(100),
                  ),
                ),
              ),
            ),
            if (ticket.status != 'closed') ...[
              const Divider(height: 1),
              _ReplyComposer(
                controller: _replyController,
                sending: _sending,
                onSend: _sendReply,
              ),
            ],
          ],
        ),
      ),
    );
  }
}

class _TicketHeader extends StatelessWidget {
  const _TicketHeader({required this.ticket});
  final Ticket ticket;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(ticket.subject, style: theme.textTheme.titleLarge),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            children: [
              Chip(label: Text(ticket.category)),
              Chip(label: Text(ticket.priority)),
              Chip(
                label: Text(ticket.status),
                backgroundColor: _statusColor(context, ticket.status),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Color _statusColor(BuildContext context, String status) {
    return switch (status) {
      'open' => Theme.of(context).colorScheme.primaryContainer,
      'in_progress' => Colors.orange.shade100,
      'resolved' => Colors.green.shade100,
      'closed' => Theme.of(context).colorScheme.surfaceContainerHighest,
      _ => Theme.of(context).colorScheme.surfaceContainerHighest,
    };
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
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.all(8),
        child: Row(
          children: [
            Expanded(
              child: TextField(
                controller: controller,
                decoration: const InputDecoration(
                  hintText: 'Type a reply...',
                  border: OutlineInputBorder(),
                  contentPadding:
                      EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                ),
                minLines: 1,
                maxLines: 4,
              ),
            ),
            const SizedBox(width: 8),
            IconButton.filled(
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
