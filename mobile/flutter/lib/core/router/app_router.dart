import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:oolimpica/core/auth/auth_state.dart';
import 'package:oolimpica/features/activities/presentation/screens/activity_detail_screen.dart';
import 'package:oolimpica/features/activities/presentation/screens/activity_list_screen.dart';
import 'package:oolimpica/features/activities/presentation/screens/create_activity_screen.dart';
import 'package:oolimpica/features/auth/presentation/screens/login_screen.dart';
import 'package:oolimpica/features/auth/presentation/screens/register_screen.dart';
import 'package:oolimpica/features/designer/presentation/screens/designer_wizard_screen.dart';
import 'package:oolimpica/features/home/presentation/screens/home_screen.dart';
import 'package:oolimpica/features/maps/presentation/screens/nearby_poi_screen.dart';
import 'package:oolimpica/features/maps/presentation/screens/route_display_screen.dart';
import 'package:oolimpica/features/media/presentation/screens/media_gallery_screen.dart';
import 'package:oolimpica/features/messaging/presentation/screens/chat_screen.dart';
import 'package:oolimpica/features/messaging/presentation/screens/conversation_list_screen.dart';
import 'package:oolimpica/features/notifications/presentation/screens/notification_center_screen.dart';
import 'package:oolimpica/features/settings/presentation/screens/settings_screen.dart';
import 'package:oolimpica/features/social/presentation/screens/community_detail_screen.dart';
import 'package:oolimpica/features/social/presentation/screens/feed_screen.dart';
import 'package:oolimpica/features/social/presentation/screens/forum_thread_screen.dart';
import 'package:oolimpica/features/splash/presentation/screens/splash_screen.dart';
import 'package:oolimpica/features/support/presentation/screens/create_ticket_screen.dart';
import 'package:oolimpica/features/support/presentation/screens/ticket_detail_screen.dart';
import 'package:oolimpica/features/support/presentation/screens/ticket_list_screen.dart';
import 'package:oolimpica/features/tracking/presentation/screens/route_section_comparison_screen.dart';
import 'package:oolimpica/features/tracking/presentation/screens/session_summary_screen.dart';
import 'package:oolimpica/features/tracking/presentation/screens/tracking_session_screen.dart';

abstract final class AppRoutes {
  static const String splash = 'splash';
  static const String login = 'login';
  static const String register = 'register';
  static const String home = 'home';
  static const String activities = 'activities';
  static const String activityDetail = 'activityDetail';
  static const String activityCreate = 'activityCreate';
  static const String feed = 'feed';
  static const String communityDetail = 'communityDetail';
  static const String forumThread = 'forumThread';
  static const String messaging = 'messaging';
  static const String chat = 'chat';
  static const String trackingSession = 'trackingSession';
  static const String trackingSummary = 'trackingSummary';
  static const String trackingSectionComparison = 'trackingSectionComparison';
  static const String media = 'media';
  static const String notifications = 'notifications';
  static const String support = 'support';
  static const String supportCreate = 'supportCreate';
  static const String supportDetail = 'supportDetail';
  static const String settings = 'settings';
  static const String mapRoute = 'mapRoute';
  static const String mapNearby = 'mapNearby';
  static const String designer = 'designer';
}

final routerProvider = Provider<GoRouter>((ref) {
  final authStatus = ref.watch(authStatusProvider);
  return GoRouter(
    initialLocation: '/',
    debugLogDiagnostics: true,
    redirect: (context, state) {
      final status = authStatus.valueOrNull ?? AuthStatus.unknown;
      final isOnSplash = state.matchedLocation == '/';
      final isOnAuth = state.matchedLocation == '/login' ||
          state.matchedLocation == '/register';
      if (status == AuthStatus.unknown) {
        return isOnSplash ? null : '/';
      }
      if (status == AuthStatus.unauthenticated) {
        return isOnAuth ? null : '/login';
      }
      if (isOnSplash || isOnAuth) return '/home';
      return null;
    },
    routes: [
      GoRoute(
        path: '/',
        name: AppRoutes.splash,
        builder: (context, state) => const SplashScreen(),
      ),
      GoRoute(
        path: '/login',
        name: AppRoutes.login,
        builder: (context, state) => const LoginScreen(),
      ),
      GoRoute(
        path: '/register',
        name: AppRoutes.register,
        builder: (context, state) => const RegisterScreen(),
      ),
      GoRoute(
        path: '/home',
        name: AppRoutes.home,
        builder: (context, state) => const HomeScreen(),
      ),
      GoRoute(
        path: '/activities',
        name: AppRoutes.activities,
        builder: (context, state) => const ActivityListScreen(),
      ),
      GoRoute(
        path: '/activities/create',
        name: AppRoutes.activityCreate,
        builder: (context, state) => const CreateActivityScreen(),
      ),
      GoRoute(
        path: '/activities/:id',
        name: AppRoutes.activityDetail,
        builder: (context, state) => ActivityDetailScreen(
          activityId: state.pathParameters['id']!,
        ),
      ),
      GoRoute(
        path: '/feed',
        name: AppRoutes.feed,
        builder: (context, state) => const FeedScreen(),
      ),
      GoRoute(
        path: '/communities/:id',
        name: AppRoutes.communityDetail,
        builder: (context, state) => CommunityDetailScreen(
          communityId: state.pathParameters['id']!,
        ),
      ),
      GoRoute(
        path: '/forums/threads/:id',
        name: AppRoutes.forumThread,
        builder: (context, state) => ForumThreadScreen(
          threadId: state.pathParameters['id']!,
        ),
      ),
      GoRoute(
        path: '/messaging',
        name: AppRoutes.messaging,
        builder: (context, state) => const ConversationListScreen(),
      ),
      GoRoute(
        path: '/messaging/:id',
        name: AppRoutes.chat,
        builder: (context, state) => ChatScreen(
          conversationId: state.pathParameters['id']!,
        ),
      ),
      GoRoute(
        path: '/tracking/session',
        name: AppRoutes.trackingSession,
        builder: (context, state) => TrackingSessionScreen(
          activityInstanceId:
              state.uri.queryParameters['activity_instance_id'] ?? '',
        ),
      ),
      GoRoute(
        path: '/tracking/summary/:id',
        name: AppRoutes.trackingSummary,
        builder: (context, state) => SessionSummaryScreen(
          sessionId: state.pathParameters['id']!,
          activityInstanceId:
              state.uri.queryParameters['activity_instance_id'] ?? '',
        ),
      ),
      GoRoute(
        path: '/tracking/section-comparison',
        name: AppRoutes.trackingSectionComparison,
        builder: (context, state) => RouteSectionComparisonScreen(
          activityInstanceId:
              state.uri.queryParameters['activity_instance_id'] ?? '',
          currentSessionId: state.uri.queryParameters['current_session_id'],
        ),
      ),
      GoRoute(
        path: '/media',
        name: AppRoutes.media,
        builder: (context, state) => const MediaGalleryScreen(),
      ),
      GoRoute(
        path: '/notifications',
        name: AppRoutes.notifications,
        builder: (context, state) => const NotificationCenterScreen(),
      ),
      GoRoute(
        path: '/support',
        name: AppRoutes.support,
        builder: (context, state) => const TicketListScreen(),
      ),
      GoRoute(
        path: '/support/create',
        name: AppRoutes.supportCreate,
        builder: (context, state) => const CreateTicketScreen(),
      ),
      GoRoute(
        path: '/support/:id',
        name: AppRoutes.supportDetail,
        builder: (context, state) => TicketDetailScreen(
          ticketId: state.pathParameters['id']!,
        ),
      ),
      GoRoute(
        path: '/settings',
        name: AppRoutes.settings,
        builder: (context, state) => const SettingsScreen(),
      ),
      GoRoute(
        path: '/maps/routes/:id',
        name: AppRoutes.mapRoute,
        builder: (context, state) => RouteDisplayScreen(
          routeId: state.pathParameters['id']!,
        ),
      ),
      GoRoute(
        path: '/maps/nearby',
        name: AppRoutes.mapNearby,
        builder: (context, state) => const NearbyPoiScreen(),
      ),
      GoRoute(
        path: '/designer',
        name: AppRoutes.designer,
        builder: (context, state) => const DesignerWizardScreen(),
      ),
    ],
    errorBuilder: (context, state) => Scaffold(
      body: Center(child: Text('Page not found: ${state.error}')),
    ),
  );
});
