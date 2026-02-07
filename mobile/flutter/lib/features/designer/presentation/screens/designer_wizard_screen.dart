import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:oolimpica/features/designer/data/models/wizard_state.dart';
import 'package:oolimpica/features/designer/data/repositories/wizard_provider.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_additional.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_basic_info.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_data_sources.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_locality.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_openness.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_review.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_scoring.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_sport_selection.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_time.dart';
import 'package:oolimpica/features/designer/presentation/widgets/step_type_structure.dart';

class DesignerWizardScreen extends ConsumerStatefulWidget {
  const DesignerWizardScreen({super.key});

  @override
  ConsumerState<DesignerWizardScreen> createState() =>
      _DesignerWizardScreenState();
}

class _DesignerWizardScreenState extends ConsumerState<DesignerWizardScreen> {
  late final PageController _pageController;

  @override
  void initState() {
    super.initState();
    _pageController = PageController();
  }

  @override
  void dispose() {
    _pageController.dispose();
    super.dispose();
  }

  // ---- Helpers -------------------------------------------------------------

  void _animateToPage(int page) {
    _pageController.animateToPage(
      page,
      duration: const Duration(milliseconds: 300),
      curve: Curves.easeInOut,
    );
  }

  void _onNext() {
    final wizard = ref.read(wizardProvider);
    if (wizard.currentStep == WizardState.totalSteps - 1) {
      _onPublish();
      return;
    }
    ref.read(wizardProvider.notifier).nextStep();
    _animateToPage(wizard.currentStep + 1);
  }

  void _onBack() {
    final wizard = ref.read(wizardProvider);
    if (wizard.currentStep == 0) return;
    ref.read(wizardProvider.notifier).previousStep();
    _animateToPage(wizard.currentStep - 1);
  }

  Future<void> _onPublish() async {
    final notifier = ref.read(wizardProvider.notifier);
    try {
      await notifier.submit();
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Activity published successfully!')),
        );
        context.go('/activities');
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Error: $e')),
        );
      }
    }
  }

  // ---- Build ---------------------------------------------------------------

  @override
  Widget build(BuildContext context) {
    final wizard = ref.watch(wizardProvider);
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(
        leading: IconButton(
          icon: const Icon(Icons.close),
          onPressed: () {
            ref.read(wizardProvider.notifier).reset();
            context.go('/home');
          },
        ),
        title: const Text('Activity Designer'),
      ),
      body: Column(
        children: [
          // ---- Step indicator ------------------------------------------------
          _StepIndicator(
            currentStep: wizard.currentStep,
            onStepTapped: (step) {
              ref.read(wizardProvider.notifier).goToStep(step);
              _animateToPage(step);
            },
          ),

          // ---- Page view ----------------------------------------------------
          Expanded(
            child: PageView(
              controller: _pageController,
              physics: const NeverScrollableScrollPhysics(),
              children: const [
                StepSportSelection(),
                StepBasicInfo(),
                StepTypeStructure(),
                StepOpenness(),
                StepLocality(),
                StepTime(),
                StepDataSources(),
                StepScoring(),
                StepAdditional(),
                StepReview(),
              ],
            ),
          ),

          // ---- Navigation buttons -------------------------------------------
          SafeArea(
            child: Padding(
              padding:
                  const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
              child: Row(
                children: [
                  if (wizard.currentStep > 0)
                    Expanded(
                      child: OutlinedButton(
                        onPressed: _onBack,
                        child: const Text('Back'),
                      ),
                    )
                  else
                    const Spacer(),
                  const SizedBox(width: 16),
                  Expanded(
                    child: ElevatedButton(
                      onPressed: wizard.isStepValid(wizard.currentStep)
                          ? _onNext
                          : null,
                      child: Text(
                        wizard.currentStep == WizardState.totalSteps - 1
                            ? 'Publish'
                            : 'Next',
                        style: theme.textTheme.labelLarge?.copyWith(
                          color: wizard.isStepValid(wizard.currentStep)
                              ? theme.colorScheme.onPrimary
                              : null,
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// Step Indicator
// ---------------------------------------------------------------------------

class _StepIndicator extends StatelessWidget {
  const _StepIndicator({
    required this.currentStep,
    required this.onStepTapped,
  });

  final int currentStep;
  final ValueChanged<int> onStepTapped;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: List.generate(WizardState.totalSteps, (index) {
            final isActive = index == currentStep;
            final isPast = index < currentStep;
            return GestureDetector(
              onTap: () => onStepTapped(index),
              child: Padding(
                padding: const EdgeInsets.symmetric(horizontal: 4),
                child: AnimatedContainer(
                  duration: const Duration(milliseconds: 200),
                  width: isActive ? 32 : 28,
                  height: isActive ? 32 : 28,
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    color: isActive
                        ? theme.colorScheme.primary
                        : isPast
                            ? theme.colorScheme.primary.withAlpha(60)
                            : theme.colorScheme.surfaceContainerHighest,
                  ),
                  alignment: Alignment.center,
                  child: Text(
                    '${index + 1}',
                    style: theme.textTheme.labelSmall?.copyWith(
                      color: isActive
                          ? theme.colorScheme.onPrimary
                          : isPast
                              ? theme.colorScheme.primary
                              : theme.colorScheme.onSurface,
                      fontWeight:
                          isActive ? FontWeight.bold : FontWeight.normal,
                    ),
                  ),
                ),
              ),
            );
          }),
        ),
      ),
    );
  }
}
