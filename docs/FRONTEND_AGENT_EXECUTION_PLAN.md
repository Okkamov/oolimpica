# Frontend Conductor/Worker Execution Plan (TDD)

> Date: 2026-02-10  
> Scope: Web frontend delivery plan using Conductor + Worker agents  
> Input docs: `docs/FRONTEND_WEB_TDD_ARCHITECTURE.md`, `docs/ARCHITECTURE.md`, `LEGACY_ARCHITECTURE.md`

## 1) Operating Model

Core principle: **Conductor writes failing tests and acceptance checks; Workers implement until green.**

- Conductor owns architecture, test specs, contract fixtures, integration review.
- Workers own implementation inside bounded feature slices.
- Every wave follows RED -> GREEN -> REFACTOR.

## 2) Agent Roles

### Conductor agent

Responsibilities:

- Define/maintain frontend architecture boundaries.
- Write failing tests first (unit/component/integration/e2e).
- Produce contract fixtures from backend DTO expectations.
- Dispatch scoped tasks with exact file targets.
- Run integration verification across the frontend workspace.

### Worker agents

Recommended parallel workers:

- W1: Frontend foundation (Nuxt, tooling, test setup, API core)
- W2: Auth + activity features
- W3: Designer + offline sync
- W4: Tracking + maps + realtime + social shells

Each worker:

- must not edit Conductor-authored test intent (unless explicitly requested),
- must make failing tests pass with minimal implementation,
- must keep lint/type/test checks green for owned scope.

## 3) Wave Plan

## Wave F0 (Conductor only, RED)

Deliverables:

- Create frontend folder skeleton and baseline config.
- Add failing smoke tests:
  - app loads
  - auth guard blocks anonymous route
  - API client maps backend error payload

Exit criteria:

- `npm run test:unit` runs and fails for expected RED tests.
- `npm run test:e2e` includes one failing smoke scenario.

## Wave F1 (W1 GREEN, foundation)

Scope:

- Project scaffolding (`frontend/web`), Vitest, Playwright, MSW, Pinia, strict TS.
- Shared API client and error mapper.

Conductor dispatch package:

- failing tests in `tests/unit/foundation/*`
- minimum expected interfaces (`services/api/client.ts`, `stores/auth.store.ts`)

Exit criteria:

- foundation test suite green
- `npm run build` succeeds
- no TypeScript errors

## Wave F2 (W2 GREEN, auth + activity shell)

Scope:

- auth pages and auth lifecycle
- activity list/detail/publish/deprecate flows

Conductor RED assets:

- failing tests for:
  - register/login/refresh behavior
  - activity list filters and transition actions
  - route protection and redirect flow

Exit criteria:

- auth/activity tests green (unit+component+integration)
- E2E: Register -> Login -> Activity list

## Wave F3 (W3 GREEN, designer wizard MVP)

Scope:

- wizard steps, validation, local draft persistence
- submit/publish activity through backend routes
- basic conflict policy wiring

Conductor RED assets:

- failing tests for step progression, persistence recovery, payload mapping, conflict prompts

Exit criteria:

- designer tests green
- E2E: complete wizard and publish activity

## Wave F4 (W4 GREEN, tracking + realtime MVP)

Scope:

- tracking session UI
- map integration
- point batch ingest path
- realtime subscription and reconnect loop

Conductor RED assets:

- failing tests for offline queue replay, ws reconnect, marker updates, session complete flow

Exit criteria:

- tracking/realtime tests green
- E2E: start tracking -> reconnect -> complete

## Wave F5 (W4 or split W2+W4, social MVP)

Scope:

- feed and forum read flows
- messaging baseline with reconnect queue

Conductor RED assets:

- failing tests for feed caching, message queue flush, permission error UX

Exit criteria:

- social tests green
- E2E: open feed -> open thread -> send message

## Wave F6 (Conductor REFACTOR and hardening)

Scope:

- cross-domain integration review
- coverage improvements
- flaky test elimination
- performance sanity checks for realtime/offline critical paths

Exit criteria:

- all frontend suites green and stable
- coverage thresholds met
- release checklist complete

## 4) Dispatch Template (Conductor -> Worker)

Use this structure for each task:

1. Task goal and scope boundaries
2. Files allowed to modify
3. Tests that define behavior (failing inputs)
4. Commands to run locally
5. Acceptance criteria (all-green commands + no TODO stubs)

Required command set:

- `npm run test:unit`
- `npm run test:e2e` (or scoped e2e)
- `npm run build`
- `npm run check`

## 5) Ownership Matrix by Path

- Conductor-owned:
  - `frontend/web/tests/**` (initial RED specs)
  - architecture and contracts docs
- Worker-owned implementation:
  - `frontend/web/pages/**`
  - `frontend/web/components/**`
  - `frontend/web/composables/**`
  - `frontend/web/stores/**`
  - `frontend/web/services/**`

If a worker needs to change test intent, it must be escalated to Conductor first.

## 6) Risk Controls

- Contract drift with backend:
  - mitigation: contract tests against backend DTO fixtures and route expectations
- Offline complexity:
  - mitigation: dedicated sync-engine unit tests + forced offline e2e flows
- Realtime instability:
  - mitigation: deterministic reconnect tests and bounded queue policies
- Agent overlap/conflicts:
  - mitigation: strict path ownership per wave

## 7) Done Criteria for the Entire Frontend Program

- All planned waves complete with RED->GREEN->REFACTOR evidence.
- Critical journeys are E2E tested and green.
- Designer and tracking offline scenarios are proven by automated tests.
- Frontend integration with backend routes is contract-verified.
- Docs and task templates remain current for next wave onboarding.
