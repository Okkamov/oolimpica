# Oolimpica Web Frontend Architecture (TDD-First)

> Date: 2026-02-10  
> Basis: `docs/ARCHITECTURE.md`, `LEGACY_ARCHITECTURE.md`, backend routes/modules/tests

## 1) Scope and Constraints

This design targets the web frontend expected by the architecture:

- Runtime: Nuxt 4 + Vue 3 + TypeScript (`docs/ARCHITECTURE.md`).
- Product-critical modes: Activity Designer and Live Tracking.
- Hard constraints:
  - Offline-first for Designer and Tracking.
  - Activity behavior is defined by Activity IR, not UI state execution.
  - Real-time UX with low-latency updates.
  - TDD as non-negotiable development process.

The backend integration surface is already present in `backend/monolith/src/routes/` and includes:

- Auth: `/auth/register`, `/auth/login`, `/auth/refresh`
- Activities: `/activities/*`
- Tracking: `/tracking/sessions/*`
- Additional domains already routed: communities, groups, feed, forum, messaging, maps, moderation, notifications, support, audit.

## 2) Target Web App Structure

Planned repo path:

`frontend/web/`

Current structure:

```text
frontend/web/
  app.vue
  nuxt.config.ts
  pages/
    auth/
    dashboard/
    activities/
    tracking/
    designer/
    social/
  components/
    auth/
    activity/
    tracking/
    designer/
    social/
    shared/
  composables/
    useAuth.ts
    useActivities.ts
    useTracking.ts
    useDesigner.ts
    useRealtime.ts
    useSync.ts
  stores/
    auth.store.ts
    activity.store.ts
    tracking.store.ts
    designer.store.ts
    social.store.ts
    sync.store.ts
  services/
    api/
      client.ts
      auth.api.ts
      activities.api.ts
      tracking.api.ts
      social.api.ts
    realtime/
      ws-client.ts
      topic-router.ts
    storage/
      indexeddb.ts
      opfs.ts
      cache-repo.ts
    sync/
      sync-engine.ts
      conflict-policy.ts
  middleware/
    auth.global.ts
  plugins/
    api-client.ts
    maplibre.client.ts
  tests/
    unit/
    component/
    integration/
    contract/
    e2e/
```

Validation baseline for this frontend:

- `npm run lint`
- `npm run check`
- `npm run test:unit`
- `npm run test:e2e`
- `npm run build`

Playwright smoke tests now wait for a small app hydration marker before
interacting with auth forms so SSR-first pages are exercised reliably in CI.

## 3) Frontend Domain Boundaries

### Auth domain

- Handles register/login/refresh against `/auth/*`.
- Stores session state in memory + secure cookie strategy aligned with backend token flow.
- Provides route guards and transparent refresh.

### Activity domain

- CRUD + lifecycle transitions through `/activities/*`.
- Models activity definition states and instance states exactly as backend contracts.
- Exposes list filtering/pagination compatible with backend query params.

### Designer domain

- Three user surfaces (Wizard, Visual, DSL) produce one internal document model.
- Compiler boundary: UI document -> Activity IR payload (server remains authority).
- Offline editing with local persistence and sync queue.

### Tracking domain

- Session lifecycle through `/tracking/sessions/*`.
- Ingests points in batches and stages offline points when disconnected.
- Map rendering and live participant overlays.

### Social domain

- Communities/groups/feed/forum/messaging consume existing monolith routes.
- Split read-side caches (fast feed/forum) from write-side mutation queues.

## 4) Data and State Architecture

- UI state: Pinia feature stores.
- Server state: service layer + per-feature query composables.
- Offline storage:
  - IndexedDB for structured entities (drafts, queued mutations, cached feeds).
  - OPFS for large blobs (map regions/media drafts).
- Deterministic local event log for:
  - tracking point append
  - designer edits
  - outgoing messages
- Sync engine responsibilities:
  - replay unsynced events
  - deduplicate with idempotency keys
  - resolve conflicts (MVP LWW, fork on structural designer conflicts)

## 5) API and Realtime Integration Contracts

### HTTP contract layer

- Single typed `ApiClient` with:
  - auth header injection
  - retry/backoff policy
  - normalized error mapping
- Error mapping:
  - `401`: refresh attempt -> login redirect
  - `403`: permission-denied UI states
  - `409`: conflict workflows
  - `422/400`: form field errors

### Realtime layer

- `ws-client` manages connection lifecycle and tokenized handshake.
- `topic-router` maps domain subscriptions (tracking/chat/notifications/feed).
- Backpressure strategy:
  - queue size limits
  - drop/coalesce low-priority updates
  - hard fail for integrity-critical tracking events

## 6) TDD Test Architecture for the Web Frontend

## 6.1 Testing stack

- Unit + component: Vitest + Vue Test Utils
- API mocking: MSW
- E2E: Playwright
- Contract checks: Pact-style JSON contract snapshots against backend DTOs
- Coverage gates: `c8`

## 6.2 TDD levels and ownership

1. Unit tests: pure logic (validation, reducers, conflict policies, mappers)
2. Component tests: UI behavior (forms, wizard steps, map controls)
3. Integration tests: store + composable + mocked API
4. Contract tests: DTO compatibility with backend request/response schemas
5. E2E tests: cross-domain user journeys
6. Offline resilience tests: network down/up transitions and sync replay

## 6.3 Mandatory RED-GREEN-REFACTOR workflow

For every feature:

1. RED: write failing unit/component/integration test for the behavior.
2. GREEN: implement the minimum code to pass.
3. REFACTOR: cleanup while tests remain green.
4. Add one regression test for every bug found during review.

No production frontend code is accepted without a preceding failing test.

## 6.4 Initial critical test suites

### Auth

- register form validation and submit behavior
- login + refresh orchestration
- expired-token retry and eventual logout

### Activities

- list filtering and pagination parameter mapping
- publish/deprecate transitions and disabled UI states
- optimistic state update rollback on API failure

### Designer

- wizard step validity gates
- offline draft persistence and recovery
- IR payload generation from wizard/visual/DSL adapters
- conflict handling path (LWW or fork prompt)

### Tracking

- session start/stop flow
- batch point ingestion mapping
- offline queue and replay ordering
- map marker updates from realtime events

### Social

- feed loading and caching behavior
- message queue flush on reconnect
- moderation-related permission UX states

## 6.5 E2E minimum scenarios (must stay green)

1. Register -> Login -> Dashboard
2. Create activity via wizard -> Publish
3. Start tracking -> Offline period -> Reconnect -> Sync -> Complete
4. View feed and open forum thread

## 7) Incremental Build Plan for Frontend (aligned with backend)

Phase F1: Foundation
- scaffold Nuxt app, testing stack, API client, auth guard

Phase F2: Auth + shell
- auth pages, session lifecycle, protected navigation

Phase F3: Activity list/details/lifecycle
- activity pages and transitions

Phase F4: Designer wizard MVP
- wizard forms, draft persistence, submit/publish flow

Phase F5: Tracking MVP
- tracking session UI, map view, offline queue/sync

Phase F6: Social MVP
- feed, forum read/write, messaging basics

Each phase exits only when unit/component/integration/e2e tests for that phase are green.

## 8) Definition of Done (Frontend)

- All new behavior implemented via RED-GREEN-REFACTOR.
- Unit+component+integration tests green.
- Relevant contract tests green against backend DTO expectations.
- E2E path for changed domain green.
- Coverage gates met (target: >=80% overall frontend, >=90% business logic modules).
- Offline behavior explicitly tested for Designer and Tracking.
