import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:oolimpica/core/auth/auth_state.dart';

enum ThemeSetting { light, dark, system }

final themeSettingProvider = StateProvider<ThemeSetting>((ref) => ThemeSetting.system);
final pushNotificationsProvider = StateProvider<bool>((ref) => true);

class SettingsScreen extends ConsumerWidget {
  const SettingsScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final themeSetting = ref.watch(themeSettingProvider);
    final pushEnabled = ref.watch(pushNotificationsProvider);

    return Scaffold(
      appBar: AppBar(title: const Text('Settings')),
      body: ListView(
        children: [
          _SectionHeader(title: 'Account', theme: theme),
          ListTile(
            leading: const Icon(Icons.email_outlined),
            title: const Text('Email'),
            subtitle: const Text('user@example.com'),
          ),
          ListTile(
            leading: const Icon(Icons.person_outline),
            title: const Text('Display Name'),
            subtitle: const Text('Tap to edit'),
            onTap: () {},
          ),
          ListTile(
            leading: const Icon(Icons.camera_alt_outlined),
            title: const Text('Avatar'),
            subtitle: const Text('Change profile picture'),
            onTap: () {},
          ),
          const Divider(),
          _SectionHeader(title: 'Appearance', theme: theme),
          ListTile(
            leading: const Icon(Icons.palette_outlined),
            title: const Text('Theme'),
            trailing: SegmentedButton<ThemeSetting>(
              segments: const [
                ButtonSegment(value: ThemeSetting.light, icon: Icon(Icons.light_mode, size: 18)),
                ButtonSegment(value: ThemeSetting.dark, icon: Icon(Icons.dark_mode, size: 18)),
                ButtonSegment(value: ThemeSetting.system, icon: Icon(Icons.settings_suggest, size: 18)),
              ],
              selected: {themeSetting},
              onSelectionChanged: (v) =>
                  ref.read(themeSettingProvider.notifier).state = v.first,
            ),
          ),
          const Divider(),
          _SectionHeader(title: 'Notifications', theme: theme),
          SwitchListTile(
            secondary: const Icon(Icons.notifications_outlined),
            title: const Text('Push Notifications'),
            value: pushEnabled,
            onChanged: (v) =>
                ref.read(pushNotificationsProvider.notifier).state = v,
          ),
          const Divider(),
          _SectionHeader(title: 'Privacy', theme: theme),
          ListTile(
            leading: const Icon(Icons.privacy_tip_outlined),
            title: const Text('Privacy Policy'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () {},
          ),
          const Divider(),
          _SectionHeader(title: 'Offline', theme: theme),
          ListTile(
            leading: const Icon(Icons.cloud_off_outlined),
            title: const Text('Offline Settings'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () {},
          ),
          const Divider(),
          _SectionHeader(title: 'Support', theme: theme),
          ListTile(
            leading: const Icon(Icons.support_agent_outlined),
            title: const Text('Support Tickets'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => context.go('/support'),
          ),
          const Divider(),
          _SectionHeader(title: 'About', theme: theme),
          ListTile(
            leading: const Icon(Icons.info_outline),
            title: const Text('Version'),
            subtitle: const Text('0.1.0+1'),
          ),
          ListTile(
            leading: const Icon(Icons.description_outlined),
            title: const Text('Licenses'),
            onTap: () => showLicensePage(
              context: context,
              applicationName: 'Oolimpica',
              applicationVersion: '0.1.0+1',
            ),
          ),
          const Divider(),
          Padding(
            padding: const EdgeInsets.all(16),
            child: OutlinedButton.icon(
              onPressed: () async {
                await ref.read(authStatusProvider.notifier).logout();
              },
              icon: const Icon(Icons.logout),
              label: const Text('Sign Out'),
              style: OutlinedButton.styleFrom(
                foregroundColor: theme.colorScheme.error,
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _SectionHeader extends StatelessWidget {
  const _SectionHeader({required this.title, required this.theme});
  final String title;
  final ThemeData theme;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 4),
      child: Text(
        title,
        style: theme.textTheme.titleSmall?.copyWith(
          color: theme.colorScheme.primary,
          fontWeight: FontWeight.w600,
        ),
      ),
    );
  }
}
