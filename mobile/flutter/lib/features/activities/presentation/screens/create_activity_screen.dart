import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:oolimpica/features/activities/data/models/activity_models.dart';
import 'package:oolimpica/features/activities/data/repositories/activity_repository.dart';

class CreateActivityScreen extends ConsumerStatefulWidget {
  const CreateActivityScreen({super.key});

  @override
  ConsumerState<CreateActivityScreen> createState() =>
      _CreateActivityScreenState();
}

class _CreateActivityScreenState extends ConsumerState<CreateActivityScreen> {
  final _formKey = GlobalKey<FormState>();
  final _nameController = TextEditingController();
  final _sportIdController = TextEditingController();
  final _descriptionController = TextEditingController();

  String _activityType = 'individual';
  String _openness = 'open';
  String _locality = 'local';
  bool _submitting = false;

  @override
  void dispose() {
    _nameController.dispose();
    _sportIdController.dispose();
    _descriptionController.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    if (!_formKey.currentState!.validate()) return;

    setState(() => _submitting = true);
    try {
      final repo = ref.read(activityRepositoryProvider);
      await repo.createActivity(
        CreateActivityRequest(
          name: _nameController.text.trim(),
          sportId: _sportIdController.text.trim(),
          description: _descriptionController.text.trim().isEmpty
              ? null
              : _descriptionController.text.trim(),
          activityType: _activityType,
          openness: _openness,
          locality: _locality,
        ),
      );
      ref.invalidate(activityListProvider);
      if (mounted) context.go('/activities');
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Error: $e')),
        );
      }
    } finally {
      if (mounted) setState(() => _submitting = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(
        leading: IconButton(
          icon: const Icon(Icons.arrow_back),
          onPressed: () => context.go('/activities'),
        ),
        title: const Text('Create Activity'),
      ),
      body: SingleChildScrollView(
        padding: const EdgeInsets.all(16),
        child: Form(
          key: _formKey,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              // Name
              TextFormField(
                controller: _nameController,
                decoration: const InputDecoration(
                  labelText: 'Activity Name',
                  hintText: 'e.g. 5K Morning Run',
                  prefixIcon: Icon(Icons.edit_outlined),
                ),
                textInputAction: TextInputAction.next,
                validator: (v) {
                  if (v == null || v.trim().isEmpty) {
                    return 'Name is required';
                  }
                  return null;
                },
              ),
              const SizedBox(height: 16),

              // Sport ID
              TextFormField(
                controller: _sportIdController,
                decoration: const InputDecoration(
                  labelText: 'Sport ID',
                  hintText: 'e.g. running',
                  prefixIcon: Icon(Icons.sports_outlined),
                ),
                textInputAction: TextInputAction.next,
                validator: (v) {
                  if (v == null || v.trim().isEmpty) {
                    return 'Sport ID is required';
                  }
                  return null;
                },
              ),
              const SizedBox(height: 16),

              // Activity Type
              Text(
                'Activity Type',
                style: theme.textTheme.titleSmall
                    ?.copyWith(fontWeight: FontWeight.w600),
              ),
              const SizedBox(height: 8),
              SegmentedButton<String>(
                segments: const [
                  ButtonSegment(
                    value: 'individual',
                    label: Text('Individual'),
                    icon: Icon(Icons.person),
                  ),
                  ButtonSegment(
                    value: 'group',
                    label: Text('Group'),
                    icon: Icon(Icons.group),
                  ),
                ],
                selected: {_activityType},
                onSelectionChanged: (s) =>
                    setState(() => _activityType = s.first),
              ),
              const SizedBox(height: 16),

              // Openness
              Text(
                'Openness',
                style: theme.textTheme.titleSmall
                    ?.copyWith(fontWeight: FontWeight.w600),
              ),
              const SizedBox(height: 8),
              SegmentedButton<String>(
                segments: const [
                  ButtonSegment(
                    value: 'open',
                    label: Text('Open'),
                  ),
                  ButtonSegment(
                    value: 'invite_only',
                    label: Text('Invite Only'),
                  ),
                  ButtonSegment(
                    value: 'closed',
                    label: Text('Closed'),
                  ),
                ],
                selected: {_openness},
                onSelectionChanged: (s) =>
                    setState(() => _openness = s.first),
              ),
              const SizedBox(height: 16),

              // Locality
              Text(
                'Locality',
                style: theme.textTheme.titleSmall
                    ?.copyWith(fontWeight: FontWeight.w600),
              ),
              const SizedBox(height: 8),
              SegmentedButton<String>(
                segments: const [
                  ButtonSegment(
                    value: 'local',
                    label: Text('Local'),
                  ),
                  ButtonSegment(
                    value: 'regional',
                    label: Text('Regional'),
                  ),
                  ButtonSegment(
                    value: 'global',
                    label: Text('Global'),
                  ),
                ],
                selected: {_locality},
                onSelectionChanged: (s) =>
                    setState(() => _locality = s.first),
              ),
              const SizedBox(height: 16),

              // Description
              TextFormField(
                controller: _descriptionController,
                decoration: const InputDecoration(
                  labelText: 'Description (optional)',
                  hintText: 'Describe the activity...',
                  prefixIcon: Icon(Icons.description_outlined),
                  alignLabelWithHint: true,
                ),
                maxLines: 4,
                textInputAction: TextInputAction.newline,
              ),
              const SizedBox(height: 28),

              // Submit
              ElevatedButton(
                onPressed: _submitting ? null : _submit,
                child: _submitting
                    ? const SizedBox(
                        height: 20,
                        width: 20,
                        child: CircularProgressIndicator(strokeWidth: 2),
                      )
                    : const Text('Create Activity'),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
