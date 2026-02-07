# Oolimpica — Mobile Development Plan (Flutter)

> Structured for execution by a team of LLM coding agents.
> Each phase is self-contained with clear inputs, outputs, and testing criteria.
> Follows strict TDD: write failing tests first (RED), implement (GREEN), refactor.

---

## Prerequisites

| Item | Status |
|------|--------|
| Backend REST API (73 endpoints) | ✅ Deployed |
| PostgreSQL + PostGIS + TimescaleDB | ✅ Running |
| Redis, NATS, MinIO, Meilisearch | ✅ Running |
| WebSocket gateway (`ool-rt-gateway`) | ⬜ Stub only |
| Push notification service (FCM/APNs) | ⬜ Not yet |

---

## Architecture Decisions (locked)

- **Framework**: Flutter 3.x (Dart)
- **State management**: Riverpod 2.x (compile-safe, testable, supports async)
- **Navigation**: GoRouter (declarative, deep-link support)
- **HTTP client**: Dio (interceptors for JWT refresh, retry, logging)
- **WebSocket**: `web_socket_channel` + custom reconnection manager
- **Local DB**: Drift (type-safe SQLite, migrations, DAOs)
- **Maps**: `flutter_map` + `latlong2` (OSM tiles, offline PMTiles)
- **GPS**: `geolocator` + `flutter_background_service`
- **Push**: `firebase_messaging` (FCM) + `flutter_local_notifications`
- **DI**: Riverpod (no separate DI container needed)
- **Testing**: `flutter_test`, `mocktail`, `integration_test`, `patrol`
- **Code gen**: `freezed` (immutable models), `json_serializable`, `drift`

---

## Phase 0 — Project Scaffolding

**Agent**: Conductor (single agent)
**Duration**: ~30 min
**Git tag**: `mobile/v0.0-scaffold`

### Tasks

1. **Initialize Flutter project**
   ```
   mobile/flutter/
   ├── lib/
   │   ├── main.dart
   │   ├── app.dart                    # MaterialApp + GoRouter + ProviderScope
   │   ├── core/
   │   │   ├── config/                 # Environment config (API URL, etc.)
   │   │   ├── network/                # Dio client, interceptors, WebSocket manager
   │   │   ├── storage/                # Drift DB, secure storage (tokens)
   │   │   ├── auth/                   # Auth state provider, JWT refresh
   │   │   └── theme/                  # Design tokens, colors, typography
   │   ├── features/                   # Feature modules (added in later phases)
   │   ├── shared/                     # Shared widgets, extensions, utils
   │   └── l10n/                       # Localizations (arb files)
   ├── test/
   ├── integration_test/
   ├── pubspec.yaml
   └── analysis_options.yaml
   ```

2. **Configure `pubspec.yaml`** with all dependencies (pinned versions)

3. **Set up Drift database** — empty schema with migration framework

4. **Create Dio HTTP client provider** with:
   - Base URL from config
   - JSON content-type
   - Auth interceptor (attach Bearer token, auto-refresh on 401)
   - Connectivity interceptor (queue requests when offline)
   - Logging interceptor (debug mode only)

5. **Create environment config** — `ApiConfig` loaded from `--dart-define` flags

6. **Create GoRouter skeleton** — initial routes: `/splash`, `/login`, `/home`

7. **Verify**: `flutter test` passes, `flutter analyze` clean, app launches to splash screen

### Output
- Working Flutter project with core infrastructure
- Zero compile warnings
- 3 placeholder screens (splash, login, home)

---

## Phase 1 — Authentication & User Profile

**Agents**: 2 parallel
**Duration**: ~2 hours
**Git tag**: `mobile/v0.1-auth`

### Agent A: Auth Data Layer + State

| # | Task | Tests First |
|---|------|-------------|
| 1 | **Auth models** — `User`, `TokenPair`, `LoginRequest`, `RegisterRequest` with `freezed` + `json_serializable` | `test('User.fromJson roundtrip')` |
| 2 | **Auth API client** — `AuthApi` class wrapping Dio calls to `/api/v1/auth/*` | Mock Dio, test `register()`, `login()`, `refresh()` |
| 3 | **Secure token storage** — `flutter_secure_storage` wrapper for access/refresh tokens | Test read/write/delete cycle |
| 4 | **Auth state provider** — Riverpod `AsyncNotifier` managing `AuthState` (unauthenticated / authenticated / loading) | Test state transitions: login → authenticated, logout → unauthenticated, token expired → refresh → authenticated |
| 5 | **JWT interceptor** — Dio interceptor that attaches Bearer token and retries on 401 | Test 401 → refresh → retry flow with mock |
| 6 | **Auth guard** — GoRouter redirect that sends unauthenticated users to `/login` | Test redirect logic |

### Agent B: Auth UI Screens

| # | Task | Tests First |
|---|------|-------------|
| 1 | **Login screen** — email + password form, "Register" link, error display | Widget test: validates email, shows error on bad input, calls `AuthApi.login` |
| 2 | **Register screen** — email + password + confirm, strength indicator | Widget test: password strength validation, mismatched passwords, calls `AuthApi.register` |
| 3 | **TOTP setup screen** — QR code display + 6-digit code entry | Widget test: renders QR, validates 6-digit input |
| 4 | **TOTP verify screen** — code entry during login flow | Widget test: submits code, shows error on invalid |
| 5 | **Profile screen** — display name, email, avatar, edit mode | Widget test: renders user info, edit/save cycle |
| 6 | **Splash screen** — check stored token → navigate to home or login | Widget test: existing token → home, no token → login |

### Integration Test
- `integration_test/auth_flow_test.dart`: Register → Login → See home screen

### Output
- Complete auth flow with JWT management
- Auto-refresh on token expiry
- Auth guard protecting all routes

---

## Phase 2 — Activity Browser & Details

**Agents**: 2 parallel
**Duration**: ~2 hours
**Git tag**: `mobile/v0.2-activities`

### Agent A: Activity Data Layer

| # | Task | Tests |
|---|------|-------|
| 1 | **Activity models** — `ActivityDefinition`, `ActivityInstance`, `ActivityFilter` (freezed) | JSON roundtrip tests |
| 2 | **Activity API client** — `ActivityApi`: list, get, create, publish, create instance, transition | Mock Dio tests for all endpoints |
| 3 | **Activity cache** — Drift table for offline browsing of definitions | DAO tests: insert, query by filter, pagination |
| 4 | **Activity providers** — `activityListProvider` (paginated), `activityDetailProvider(id)` | Provider tests with mock API |

### Agent B: Activity UI

| # | Task | Tests |
|---|------|-------|
| 1 | **Activity list screen** — card grid/list with search bar, filter chips (sport, type, state), pull-to-refresh, infinite scroll | Widget test: renders cards, filter changes update list |
| 2 | **Activity detail screen** — hero image, description, scoring rules, map preview (if route exists), "Join" / "Start Instance" button | Widget test: renders all sections, button states |
| 3 | **Create activity (simple)** — form for name, sport, type, description → POST | Widget test: form validation, submission |
| 4 | **Instance transition UI** — bottom sheet showing current state + available transitions | Widget test: correct transitions shown per state |
| 5 | **Empty states & loading** — skeleton loaders, empty state illustrations | Widget test: loading → skeleton, empty → illustration |

### Output
- Browse, search, filter activities
- View activity details with rich layout
- Create simple activities
- Offline cache for previously viewed activities

---

## Phase 3 — Live GPS Tracking (Critical Path)

**Agents**: 3 parallel (this is the most complex mobile feature)
**Duration**: ~4 hours
**Git tag**: `mobile/v0.3-tracking`

### Agent A: GPS & Background Service

| # | Task | Tests |
|---|------|-------|
| 1 | **GPS service** — `GpsService` wrapping `geolocator`, 1 Hz capture, accuracy filtering | Unit test: mock geolocator, verify 1 Hz stream, accuracy filter |
| 2 | **Adaptive sampling** — reduce to 0.2 Hz when speed < 0.5 m/s (stationary), increase when moving | Unit test: speed → frequency mapping |
| 3 | **Background service** — `flutter_background_service` keeping GPS alive when app backgrounded (Android foreground service, iOS background location) | Integration test: service starts/stops correctly |
| 4 | **Battery optimization** — configurable power profiles (high accuracy / balanced / low power) | Unit test: profile → geolocator settings mapping |

### Agent B: Offline Buffer & Sync

| # | Task | Tests |
|---|------|-------|
| 1 | **Tracking point model** — `TrackingPoint` (timestamp, lat, lon, alt, speed, heading, accuracy, HR, cadence, power, extra) | Drift table + DAO tests |
| 2 | **Local buffer** — Drift table `tracking_points_buffer` with session foreign key | DAO: insert batch, query by session, count pending |
| 3 | **Session model** — `TrackingSession` (id, activity_instance_id, state, point_count, distance, duration) | Drift table + DAO |
| 4 | **Sync engine** — `TrackingSyncService`: batches buffered points (100/batch), POSTs to `/api/v1/tracking/sessions/{id}/points`, marks synced, retries on failure | Unit test with mock API: sync success, partial failure, retry |
| 5 | **Connectivity-aware sync** — pause sync when offline, resume when online, exponential backoff | Unit test: connectivity state → sync behavior |

### Agent C: Tracking UI

| # | Task | Tests |
|---|------|-------|
| 1 | **Tracking session screen** — full-screen map + stats overlay (distance, duration, speed, pace) | Widget test: renders map and stats |
| 2 | **Session controls** — start/pause/resume/stop buttons with confirmation dialog | Widget test: button state machine |
| 3 | **Live stats panel** — real-time distance, duration (timer), current speed, average speed, elevation | Widget test: stats update when new points arrive |
| 4 | **Track polyline** — draw GPS track on map in real-time as points arrive | Widget test: polyline updates |
| 5 | **Session summary** — post-session stats, map with full track, share button | Widget test: renders summary after completion |
| 6 | **Offline indicator** — banner showing "Recording offline — will sync when connected" | Widget test: shows/hides based on connectivity |

### Integration Test
- `integration_test/tracking_flow_test.dart`: Start session → record points → complete → see summary

### Output
- Full GPS tracking with background recording
- Offline-first point buffering with batch sync
- Real-time stats and map visualization
- Battery-conscious adaptive sampling

---

## Phase 4 — Maps & Routes

**Agents**: 2 parallel
**Duration**: ~2 hours
**Git tag**: `mobile/v0.4-maps`

### Agent A: Map Infrastructure

| # | Task | Tests |
|---|------|-------|
| 1 | **Map provider** — `flutter_map` with configurable tile source (online OSM, offline PMTiles) | Widget test: map renders, zoom/pan gestures |
| 2 | **Offline tile manager** — download OSM tile regions to local storage, serve from cache | Unit test: download region, cache hit/miss |
| 3 | **Map state provider** — camera position, zoom, visible bounds, selected markers | Provider test |
| 4 | **Route API client** — `MapsApi`: create route, get route, nearby POIs, geofence check | Mock Dio tests |

### Agent B: Map UI Features

| # | Task | Tests |
|---|------|-------|
| 1 | **Route display** — render GeoJSON route polyline on map with distance markers | Widget test: polyline rendered from waypoints |
| 2 | **POI markers** — custom markers for checkpoints, start, finish, water stations, medical | Widget test: correct icons per POI type |
| 3 | **Nearby POI search** — bottom sheet with list + map pins | Widget test: search trigger, results display |
| 4 | **Route drawing** — tap-to-add waypoints, drag to reorder, calculate total distance client-side | Widget test: tap adds point, distance updates |
| 5 | **Geofence visualization** — translucent circle overlay for active geofences | Widget test: circle renders at correct location/radius |
| 6 | **Live position overlay** — pulsing blue dot for current GPS position on map | Widget test: position updates move dot |

### Output
- Full map experience with offline support
- Route display and creation
- POI search and geofence visualization
- Integrated with tracking session map

---

## Phase 5 — Social Features

**Agents**: 2 parallel
**Duration**: ~2 hours
**Git tag**: `mobile/v0.5-social`

### Agent A: Social Data Layer

| # | Task | Tests |
|---|------|-------|
| 1 | **Community/Group models** — freezed models | JSON roundtrip |
| 2 | **Social API client** — communities CRUD, groups CRUD, membership | Mock Dio tests |
| 3 | **Feed models & API** — `FeedItem`, `FeedApi` with cursor pagination | Mock tests |
| 4 | **Feed cache** — Drift table for offline feed reading | DAO tests |
| 5 | **Forum models & API** — threads, posts CRUD | Mock tests |

### Agent B: Social UI

| # | Task | Tests |
|---|------|-------|
| 1 | **Home feed screen** — infinite scroll feed cards (activity created, joined, completed, score updated) | Widget test: renders cards, pagination |
| 2 | **Community list/detail** — card list, detail with members, join/leave buttons | Widget tests |
| 3 | **Group hierarchy** — tree view of groups, expand/collapse | Widget test: tree renders correctly |
| 4 | **Forum thread list** — threads for a community/group, create new thread | Widget tests |
| 5 | **Forum thread detail** — posts with nested replies, reply composer | Widget tests |
| 6 | **Pull-to-refresh + empty states** — consistent UX across all social screens | Widget tests |

### Output
- Activity feed with rich cards
- Community and group browsing
- Forum read/write
- Offline cached feed

---

## Phase 6 — Real-Time Messaging

**Agents**: 2 parallel
**Duration**: ~2 hours
**Git tag**: `mobile/v0.6-messaging`

### Agent A: Messaging Data Layer + WebSocket

| # | Task | Tests |
|---|------|-------|
| 1 | **WebSocket manager** — connect, authenticate, auto-reconnect with exponential backoff, heartbeat | Unit test: connect/disconnect lifecycle, reconnect on drop |
| 2 | **Message models** — `Conversation`, `Message`, `NewMessage` (freezed) | JSON roundtrip |
| 3 | **Messaging API client** — create DM, create group, send message, list messages (cursor pagination) | Mock tests |
| 4 | **Message local cache** — Drift tables for conversations + messages, offline queue for pending sends | DAO tests: insert, query, pending queue |
| 5 | **Real-time message provider** — Riverpod stream provider that merges WebSocket events with local cache | Provider test: WS message → UI update |
| 6 | **Offline message queue** — queue messages when offline, drain on reconnect in order | Unit test: queue/drain/ordering |

### Agent B: Messaging UI

| # | Task | Tests |
|---|------|-------|
| 1 | **Conversation list screen** — sorted by last message, unread badge, swipe-to-archive | Widget tests |
| 2 | **Chat screen** — message bubbles (sent/received), auto-scroll, date separators | Widget tests |
| 3 | **Message composer** — text input + send button, typing indicator | Widget tests |
| 4 | **Create DM** — user search → start conversation | Widget tests |
| 5 | **Create group chat** — multi-select users → name group → create | Widget tests |
| 6 | **Connectivity banner** — "Connecting..." / "Messages will send when online" | Widget test |

### Output
- Full DM and group messaging
- WebSocket real-time delivery
- Offline message queue with guaranteed delivery
- Chat UI with modern bubble design

---

## Phase 7 — Media & Notifications

**Agents**: 2 parallel
**Duration**: ~1.5 hours
**Git tag**: `mobile/v0.7-media-notif`

### Agent A: Media

| # | Task | Tests |
|---|------|-------|
| 1 | **Media API client** — initiate upload, get asset, list assets | Mock tests |
| 2 | **Image picker integration** — camera + gallery via `image_picker` | Unit test (mock picker) |
| 3 | **Upload service** — background upload with progress tracking, retry on failure | Unit test: progress events, retry logic |
| 4 | **Image cache** — `cached_network_image` configuration, placeholder/error widgets | Widget test |
| 5 | **Media gallery** — grid view of user's uploaded media | Widget test |

### Agent B: Notifications

| # | Task | Tests |
|---|------|-------|
| 1 | **FCM setup** — `firebase_messaging` initialization, token registration with backend | Unit test: token lifecycle |
| 2 | **Local notifications** — `flutter_local_notifications` for foreground display | Unit test: notification display |
| 3 | **Notification API client** — list, mark read, mark all read, preferences | Mock tests |
| 4 | **Notification center screen** — list with unread badge, swipe to mark read, "Mark all read" | Widget tests |
| 5 | **Notification preferences** — toggle push/email/in-app, quiet hours picker | Widget tests |
| 6 | **Deep linking** — notification tap → navigate to relevant screen (activity, message, etc.) | Unit test: payload → route mapping |

### Output
- Photo/video capture and upload
- Push notifications with deep linking
- In-app notification center
- Configurable notification preferences

---

## Phase 8 — Activity Designer (Mobile Wizard)

**Agents**: 2 parallel
**Duration**: ~3 hours
**Git tag**: `mobile/v0.8-designer`

### Agent A: Wizard Data & Logic

| # | Task | Tests |
|---|------|-------|
| 1 | **Wizard state machine** — 10-step state with validation per step, back/next/skip logic | Unit test: all transitions, validation gates |
| 2 | **Draft persistence** — save incomplete wizard to Drift, resume from any step | DAO test: save/load/delete draft |
| 3 | **Sport catalog** — local catalog of common sports with icons, search | Unit test: search, filtering |
| 4 | **Scoring rule builder model** — tree of scoring parameters, weights, formulas | Unit test: model validation, serialization |
| 5 | **Activity definition assembly** — wizard state → `NewActivityDefinition` DTO conversion | Unit test: complete wizard → valid DTO |

### Agent B: Wizard UI (10 steps)

| # | Step | Screen |
|---|------|--------|
| 1 | Sport Selection | Grid of sport cards with search, "Custom" option |
| 2 | Basic Info | Name, description, cover image picker |
| 3 | Type & Structure | Individual/Group toggle, team size slider, role editor |
| 4 | Openness | Open/Closed/Limited radio, eligibility rules form |
| 5 | Locality | Local/Global toggle, map region picker for geofence |
| 6 | Time | Interval picker, schedule builder, unlimited toggle |
| 7 | Data Sources | Checkbox list (GPS, file upload, sensors, oracles, APIs) |
| 8 | Scoring | Parameter editor, weight sliders, formula preview |
| 9 | Additional Settings | Key-value form (fees, prizes, age limits, equipment) |
| 10 | Review & Publish | Summary cards for each step, edit links, publish button |

Each step: widget test for rendering, validation, navigation.

### Integration Test
- `integration_test/designer_wizard_test.dart`: Complete all 10 steps → publish → see in activity list

### Output
- Complete 10-step activity creation wizard
- Draft persistence (resume interrupted creation)
- Works fully offline
- Publishes to backend API

---

## Phase 9 — Offline Sync & Data Integrity

**Agents**: 2 parallel
**Duration**: ~2 hours
**Git tag**: `mobile/v0.9-sync`

### Agent A: Sync Protocol

| # | Task | Tests |
|---|------|-------|
| 1 | **Vector clock** — client-side logical clock for ordering | Unit test: increment, compare, merge |
| 2 | **Change log** — Drift table tracking local mutations (entity, operation, data, timestamp) | DAO tests |
| 3 | **Sync service** — `POST /sync` with change batching, conflict detection, server change application | Unit test with mock API: clean sync, conflict scenarios |
| 4 | **Conflict resolution** — LWW for simple fields, fork+notify for activity definitions, append-only for tracking | Unit test: each conflict type resolved correctly |
| 5 | **Background sync** — periodic sync on timer + connectivity change trigger | Unit test: timer fires, connectivity trigger |

### Agent B: Offline UX

| # | Task | Tests |
|---|------|-------|
| 1 | **Connectivity provider** — Riverpod provider for online/offline state | Provider test |
| 2 | **Offline mode banner** — persistent banner when offline, auto-dismiss when online | Widget test |
| 3 | **Pending changes indicator** — badge showing number of unsynced local changes | Widget test |
| 4 | **Conflict resolution UI** — dialog showing conflicting versions, user picks winner or merges | Widget test |
| 5 | **Sync progress** — progress indicator during background sync | Widget test |
| 6 | **Stale data indicator** — "Last synced 5 min ago" on cached screens | Widget test |

### Output
- Full offline sync protocol
- Conflict detection and resolution
- User-visible sync status
- Background periodic sync

---

## Phase 10 — Support, Moderation & Settings

**Agents**: 2 parallel
**Duration**: ~1.5 hours
**Git tag**: `mobile/v0.10-support`

### Agent A: Support & Moderation Data

| # | Task | Tests |
|---|------|-------|
| 1 | **Support API client** — tickets CRUD, reply, lifecycle transitions | Mock tests |
| 2 | **Moderation API client** — submit report | Mock test |
| 3 | **Support models** — `Ticket`, `TicketMessage`, `NewTicket` (freezed) | JSON roundtrip |

### Agent B: Support & Settings UI

| # | Task | Tests |
|---|------|-------|
| 1 | **Settings screen** — account, notifications, privacy, theme, offline settings, about | Widget test |
| 2 | **Support ticket list** — user's tickets with status badges | Widget test |
| 3 | **Create ticket** — category picker, priority, subject, body form | Widget test |
| 4 | **Ticket detail + chat** — message thread with reply composer | Widget test |
| 5 | **Report content** — context menu → report with reason + description | Widget test |
| 6 | **Theme switcher** — light/dark/system theme toggle | Widget test |

### Output
- Support ticket system
- Content reporting
- Full settings screen
- Theme support

---

## Phase 11 — Integration Testing & Polish

**Agent**: Conductor + 1 agent
**Duration**: ~2 hours
**Git tag**: `mobile/v1.0-rc`

### Tasks

1. **End-to-end test suite** (Patrol/integration_test):
   - Auth flow: register → login → TOTP → home
   - Activity flow: browse → detail → create instance → start tracking → complete → see score
   - Social flow: browse communities → join → post in forum → send DM
   - Offline flow: go offline → create activity draft → track → go online → sync
   - Notification flow: receive push → tap → deep link to correct screen

2. **Performance profiling**:
   - Flutter DevTools: check for jank (>16ms frames)
   - Memory: verify no leaks in long tracking sessions
   - Startup time: target < 2 seconds to first frame
   - SQLite: verify query performance with 100K+ tracking points

3. **Accessibility audit**:
   - Semantics labels on all interactive elements
   - Screen reader navigation flow
   - Minimum touch target size (48x48dp)
   - Color contrast ratios (WCAG AA)

4. **UI polish**:
   - Consistent loading/error/empty states
   - Animations (page transitions, list item animations)
   - Haptic feedback on key actions
   - Platform-adaptive UI (Material 3 on Android, Cupertino touches on iOS)

---

## Agent Assignment Summary

| Phase | Agents | Focus | Est. Time |
|-------|--------|-------|-----------|
| 0 | 1 | Scaffold | 30 min |
| 1 | 2 | Auth | 2 h |
| 2 | 2 | Activities | 2 h |
| 3 | 3 | GPS Tracking | 4 h |
| 4 | 2 | Maps | 2 h |
| 5 | 2 | Social | 2 h |
| 6 | 2 | Messaging | 2 h |
| 7 | 2 | Media + Notifications | 1.5 h |
| 8 | 2 | Activity Designer | 3 h |
| 9 | 2 | Offline Sync | 2 h |
| 10 | 2 | Support + Settings | 1.5 h |
| 11 | 2 | Integration + Polish | 2 h |
| **Total** | **Max 3 concurrent** | | **~24 h agent-time** |

---

## Dependencies Between Phases

```
Phase 0 (scaffold)
  └──► Phase 1 (auth) ──────────────────────────────────┐
         ├──► Phase 2 (activities) ──► Phase 8 (designer) │
         │      └──► Phase 3 (tracking) ──────────────────┤
         │             └──► Phase 4 (maps)                │
         ├──► Phase 5 (social) ──► Phase 6 (messaging)    │
         ├──► Phase 7 (media + notifications)             │
         └──► Phase 10 (support + settings)               │
                                                          ▼
                                              Phase 9 (offline sync)
                                                          │
                                                          ▼
                                              Phase 11 (integration + polish)
```

Phases 2–8 and 10 can run in parallel after Phase 1.
Phase 9 depends on all feature phases.
Phase 11 is the final integration gate.

---

## Testing Pyramid

```
                    ┌─────────┐
                    │  E2E    │  5 flows (Patrol)
                   ┌┴─────────┴┐
                   │ Integration│  12 flows (integration_test)
                  ┌┴───────────┴┐
                  │  Widget     │  ~120 tests (flutter_test)
                 ┌┴─────────────┴┐
                 │   Unit        │  ~200 tests (dart test)
                 └───────────────┘
```

- **Unit**: models, services, providers, utilities (fast, no Flutter)
- **Widget**: individual screens and components (pumped widgets)
- **Integration**: multi-screen flows within the app
- **E2E**: full device tests with real backend (Patrol)

---

## Coding Standards for LLM Agents

1. **TDD mandatory** — write test file before implementation file
2. **Feature-first** — each feature is a self-contained folder under `lib/features/`
3. **Riverpod** — all state management via providers, no StatefulWidgets for business state
4. **Freezed** — all data models are immutable with `@freezed`
5. **GoRouter** — all navigation is declarative, no `Navigator.push`
6. **Drift** — all local persistence via typed DAOs, no raw SQL in features
7. **No `BuildContext` in services** — services are pure Dart, no Flutter dependency
8. **100% null-safe** — no `!` operator except in tests
9. **Doc comments** — every public API has `///` documentation
10. **Git commit per task** — each numbered task in each phase = 1 commit
