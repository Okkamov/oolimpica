## Oolimpica – System Development Plan (Architects & Team Leads, EN)

This document summarizes the **development roadmap** and **team‑level practices** for Oolimpica.

It is derived from:

- `docs/ARCHITECTURE.md`
- `docs/IMPLEMENTATION_PLAN.md`
- `docs/AGENT_WORKPLAN.md`

and reflects the current codebase state (Nuxt 4, Flutter 3.27.x, Rust/Python services).

---

### 1. Product & Architectural Goals (Recap)

High‑level goals:

- Treat **activities as smart contracts**:
  - designers (visual, wizard, DSL) all compile to an **Activity IR**;
  - execution and scoring run solely on IR and an event log.
- Provide **live tracking** at scale:
  - p95 update latency < 1s for 1M concurrent tracking users (target),
  - offline buffering and robust resync.
- Deliver a complete **competition lifecycle**:
  - design → publish → run → score → analyze → compare.
- Preserve **modular monolith** semantics:
  - clear module boundaries,
  - possibility to extract microservices later.

This plan assumes we preserve these goals while making the system production‑ready.

---

### 2. Phased Development Roadmap

The roadmap is naturally divided into **foundation**, **core flows**, and **enhancements**.

#### Phase M0 – Foundations (largely done)

Objectives:

- **Tooling & CI**
  - GitHub Actions pipeline for Rust, Python, web, and mobile (done).
  - Make targets for infra, build, test, and type checking (done).

- **Infra & data**
  - Docker Compose stack for Postgres+PostGIS+TimescaleDB, Redis, NATS, MinIO, Meilisearch (done).
  - SQL migrations for all core schemas (auth, activities, maps, tracking, scoring, media, etc.) (mostly done).

- **Test infrastructure**
  - Rust workspace tests, module‑level tests, and shared libraries aligned with TDD plan (in progress but functional).
  - Web test stack: Vitest + Playwright + MSW (done).
  - Flutter test stack: widget/unit tests for key views (partial; can expand).

Exit criteria:

- CI green on `main` and `develop`.
- `make infra-up`, `make db-migrate`, `make backend-run`, `make frontend-dev` work end‑to‑end.

#### Phase M1 – Core MVP (mostly done, needs hardening)

Focus:

1. **Auth & identity**
   - Registration, login, logout, password verification.
   - Refresh tokens with server‑side session storage and rotation.
   - Email normalization and basic user profile routes.

2. **Activity lifecycle**
   - Create activity definitions from wizard/IR.
   - Publish/deprecate definitions.
   - Create activity instances and transition states safely (server‑side validation).

3. **Maps & routes**
   - Store and retrieve route geometries.
   - Link activities to routes transactionally.
   - Render routes on web and mobile maps.

4. **Tracking & scoring**
   - Store tracking points and sessions.
   - Score events according to per‑activity config.
   - Produce leaderboards, including extramural route‑section comparison.

5. **Media & social**
   - Basic media upload & status tracking.
   - Minimal messaging/social support for flows used in tests.

Exit criteria:

- End‑to‑end flows for:
  - register → login → dashboard,
  - create activity with route → publish → create instance,
  - start tracking → record points → complete → score → compare section,
  - view social feed and basic messaging,
  all passing automated tests (API + web + mobile where applicable).

#### Phase M2 – Hardening & Observability

Goals:

- **Error handling & contracts**
  - Ensure all modules map domain errors to meaningful HTTP status codes.
  - Tighten DTO validation on boundaries (backend <-> clients).

- **Observability**
  - Introduce consistent logging (structured logs) across modules.
  - Add metrics for key flows (auth, tracking, scoring, route comparison).
  - Wire up health endpoints per service.

- **Security**
  - Enforce TLS in non‑local environments.
  - Lock down CORS and headers on gateway.
  - Make `cargo audit` and npm audit (at least `--audit-level=high`) part of a periodic or release process.

Exit criteria:

- Clear runbooks for common failures (see `ADMIN_OPERATIONS_*` docs).
- Basic dashboards and alerts defined for staging/production.

#### Phase M3 – Scale‑out and Advanced Features

After M2 the system should be suitable for a controlled beta.  
M3 focuses on resilience and advanced product features:

- **Scalability**
  - Horizontal scaling of monolith and gateway.
  - Stress tests for tracking and scoring pipelines.

- **Moderation & support**
  - Full implementation of moderation pipeline from ADRs.
  - Support dashboard (separate Nuxt app or module).

- **Advanced analytics**
  - More sophisticated comparison modes and cross‑activity analytics.

Exit criteria:

- Verified capacity for the target user load (or at least a realistic subset).
- Stable moderation/support flows.

---

### 3. Current Status and Gaps

As of now (based on recent changes in this repo):

- **Backends**
  - Monolith compiles and passes module tests.
  - Activity → route linking, scoring ingestion, refresh token sessions, and key auth flows have tests and have been hardened.

- **Web**
  - Nuxt 4 migration is complete.
  - Vitest unit tests and Playwright smoke tests are green.

- **Mobile**
  - Flutter app builds, codegen runs, analyze/tests are green in CI.
  - Extramural route section comparison is implemented on both backend and mobile.

**Not yet complete / future work:**

- Production‑grade deployment manifests (Helm/Kustomize).
- Full coverage for all modules (coverage is not yet enforced in CI).
- Advanced moderation/support UX and associated backend modules.

---

### 4. Team Structure and Responsibilities (Suggested)

You can adjust this to your actual team, but a good starting point:

- **Architecture / Platform**
  - Owns `docs/ARCHITECTURE.md`, ADRs, and high‑level API contracts.
  - Responsible for cross‑cutting concerns: auth model, error handling, logging, metrics, CI/CD, infra.

- **Backend feature teams (Rust)**
  - Work per module: `ool-activity`, `ool-tracking`, `ool-maps`, `ool-scoring`, `ool-media`, `ool-social`, etc.
  - Each team is accountable for:
    - their module’s service, repository, and tests,
    - the module’s routes in the monolith.

- **Services (Python)**
  - Analytics, DSL, moderation pipelines, coaching integrations.
  - Collaborate closely with Rust teams on event contracts and APIs.

- **Frontend (web & mobile)**
  - Web: Nuxt 4 app (`frontend/web`).
  - Mobile: Flutter app (`mobile/flutter`).
  - Ensure client contracts stay aligned with backend and keep UI flows covered by tests.

---

### 5. Development Practices and Process

#### 5.1. TDD as primary workflow

The project is designed to be test‑driven:

- Write/extend tests **first** (Rust, web, mobile), then implement.
- Tests and traits serve as the spec:
  - Traits → shape of APIs,
  - Tests → exact behavior.

Leads should:

- enforce tests for all new features,
- use tests to document edge cases and regressions.

#### 5.2. Branching & releases

Recommended:

- Feature branches off `develop` (or `main` for hotfixes).
- Merge via PR with green CI.
- Tag releases (e.g. `v0.1.0`) and, over time, trigger image builds and deployments.

#### 5.3. Code review

Focus on:

- business invariants (e.g. state transitions, consistency between activity and route),
- DB access patterns and migrations,
- API contract stability (avoid breaking clients silently),
- test quality (clear, focused tests, minimal mocking).

---

### 6. Near‑Term Priorities (Next 2–3 Iterations)

For architects/team leads, a reasonable near‑term focus is:

1. **Production‑grade deployment**
   - Add Kubernetes manifests or Helm charts.
   - Define environments: dev, staging, production.
   - Document load‑testing strategy and SLAs/SLOs.

2. **Observability baseline**
   - Implement structured logging across modules.
   - Expose /health and /metrics endpoints.
   - Set up minimal Prometheus/Grafana stack and 3–5 key dashboards.

3. **Coverage and contract tests**
   - Add coverage jobs (Rust, Python, web) in CI (even if initially advisory).
   - Expand contract tests at the HTTP boundary for critical routes (auth, tracking, scoring, maps).

4. **Moderation & support flows**
   - Implement the moderation pipeline from ADR‑004 and related docs.
   - Flesh out support UI and backend endpoints.

---

### 7. Long‑Term Evolution

If the system grows beyond what a modular monolith can comfortably handle:

- Identify clear seams for extraction:
  - tracking/scoring,
  - media,
  - social/messaging.
- Introduce:
  - explicit event schemas for cross‑service communication,
  - separate scaling for read‑heavy services (feeds, analytics, leaderboards).

The key is to **preserve clear boundaries** already present in modules and repositories so that extraction is a deployment concern, not a rewrite.

---

This plan should help architects and team leads sequence work, manage technical debt, and align teams on how Oolimpica should evolve over time.

