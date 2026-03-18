## Oolimpica – Developer Onboarding Guide (EN)

Welcome to the Oolimpica project.  
This document is a **practical onboarding guide** for a new software engineer:

- what the project is about,
- how the codebase is structured,
- how to set up your environment,
- how to run, test, and contribute safely.

For deep architecture details, see `docs/ARCHITECTURE.md` and `docs/IMPLEMENTATION_PLAN.md`.

---

### 1. What is Oolimpica?

Oolimpica is a platform for **amateur sports competitions** with four core pillars:

- **Activity Designer** – define competition formats like smart contracts (visual editor, wizard, Starlark DSL).
- **Live Tracking** – real‑time GPS tracking with offline support and server‑side scoring.
- **Social / Community** – feeds, forums, messaging, hierarchical communities and groups.
- **Analytics / Scoring** – compare results across activities and route sections, leaderboards, external integrations.

The backend is a **Rust modular monolith** plus Python sidecars, with:

- Postgres (+ PostGIS + TimescaleDB) as the primary store,
- Redis, NATS, MinIO, Meilisearch for supporting functionality,
- a Nuxt 4 web frontend and a Flutter mobile app.

---

### 2. Repository Layout (High‑Level)

From the project root:

```text
backend/        # Rust workspace: monolith, gateway, modules, shared libs, migrations
services/       # Python services (analytics, DSL, moderation, coach, etc.)
frontend/web/   # Nuxt 4 web app (Vue 3 + TypeScript + Pinia + Vitest + Playwright)
mobile/flutter/ # Flutter mobile client (Android/iOS)
infra/          # Docker Compose & infra-related config
docs/           # Architecture docs, ADRs, plans, diagrams
proto/          # Protobuf / gRPC definitions (future extension)
tests/          # Cross-service tests (E2E/load), if present
Makefile        # Common dev and CI-friendly commands
```

Rust workspace members (see `backend/Cargo.toml`):

- `monolith/` – main HTTP API.
- `gateway/` – edge gateway (HTTP/gRPC/WebSocket).
- `modules/ool-*` – feature modules (auth, activity, designer, maps, tracking, scoring, media, social, etc.).
- `shared/ool-*` – shared domain, events, DB, common utilities.

---

### 3. Tech Stack (Quick Reference)

- **Backend**
  - Language: Rust 1.84+
  - Framework: `axum`, `tower`, `sqlx`
  - DB: PostgreSQL 16 + PostGIS + TimescaleDB
  - Messaging: NATS
  - Cache/store: Redis
  - Media: MinIO (S3‑compatible)
  - Auth: JWT, Argon2id, refresh sessions, TOTP (planned).

- **Sidecars**
  - Language: Python 3.12+
  - Dependency/tooling: `uv`
  - Framework: FastAPI / Uvicorn (per service).

- **Frontend**
  - Nuxt 4 + Vue 3
  - TypeScript
  - Pinia store
  - Vitest + Vue Test Utils
  - Playwright for E2E.

- **Mobile**
  - Flutter 3.27.x
  - Dart 3.6.x
  - `flutter_map`, `geolocator`
  - Drift/SQLite for local storage.

---

### 4. Local Environment Setup

#### 4.1. Install toolchains

Required:

- **Rust** – via [`rustup`](https://rustup.rs/) (toolchain stable, components `clippy` and `rustfmt`).
- **Python 3.12+** and [`uv`](https://docs.astral.sh/uv/).
- **Node.js 22+** and npm (Node 22.22.x is used in CI).
- **Flutter SDK** – 3.27.x (see `mobile/flutter` CI config).
- **Docker + Docker Compose** – for infra services.

#### 4.2. Clone and bootstrap

```bash
git clone https://github.com/oolimpica/oolimpica.git
cd oolimpica

# 1) Start infra (Postgres, Redis, NATS, Meilisearch, MinIO)
make infra-up

# 2) Install Python service deps
make services-install

# 3) Apply DB migrations for the monolith
make db-migrate
```

You should now be able to run the main components:

```bash
# Rust monolith (backend API)
make backend-run

# Python services (in another terminal, when you need them)
make services-run

# Web frontend (Nuxt dev server)
make frontend-dev
```

Open `http://127.0.0.1:3000` in your browser for the web UI.

---

### 5. Running Tests and Checks

Top‑level targets (from project root):

```bash
make check      # All static checks (Rust, Python, web, mobile)
make test       # All tests (Rust, Python, web unit, mobile)

make test-rust        # Rust tests only
make test-python      # Python tests only
make frontend-test-unit  # Web unit + component tests (Vitest)
make frontend-test-e2e   # Web E2E smoke tests (Playwright)
make mobile-test       # Flutter tests
```

You are strongly encouraged to run at least:

- `make check` before committing,
- `make test` before opening a PR that touches multiple layers.

CI will run a stricter subset and fail fast on:

- Rust: fmt/clippy/test,
- Python: `ruff`, `mypy`, `pytest`,
- Web: `npm run lint`, `npm run check`, `npm run test:e2e`, `npm run build`,
- Mobile: `flutter analyze`, `flutter test`.

---

### 6. Coding & Testing Conventions

- **Rust**
  - Use the existing domain types from `backend/shared/ool-domain` and repository traits from `backend/shared/ool-db`.
  - Error handling via `thiserror` + module‑specific error enums, mapped to HTTP in monolith routes.
  - Prefer `sqlx::query!` / `sqlx::query_as!` with compile‑time checking.
  - Follow test naming pattern described in `docs/IMPLEMENTATION_PLAN.md` (e.g. `test_do_something_when_condition_then_result`).

- **Python**
  - Dependencies managed via `uv` and `uv.lock`.
  - Keep FastAPI apps small and composable; reuse shared DTOs/config where possible.

- **Web**
  - API access goes through `frontend/web/services/api/*` and `services/api/factory.ts`.
  - Keep business state in Pinia stores under `stores/*`.
  - Prefer Vitest for units/components; Playwright is for small smoke flows, not exhaustive E2E.

- **Mobile**
  - Use Riverpod for state management.
  - Keep HTTP contracts aligned with backend DTOs; avoid hard‑coding assumptions that aren’t enforced server‑side.

---

### 7. Where to Start Reading Code

Good starting points:

- **Domain & types**
  - `backend/shared/ool-domain/src/*.rs` – core domain models.
  - `backend/shared/ool-db/src/lib.rs` – repository traits (contracts to DB).

- **HTTP surface**
  - `backend/monolith/src/routes/*.rs` – REST/HTTP endpoints per domain.
  - `backend/modules/*/src/service.rs` – business logic per module.

- **Frontend**
  - `frontend/web/app.vue`, `frontend/web/pages/*.vue` – top‑level pages.
  - `frontend/web/stores/*.store.ts` – Pinia stores.
  - `frontend/web/tests/*` – Vitest and Playwright tests as living specs.

- **Mobile**
  - `mobile/flutter/lib/features/*` – by domain (activities, tracking, maps, media, auth).

For a deeper planner‑level view, read:

- `docs/ARCHITECTURE.md` – high‑level architecture.
- `docs/IMPLEMENTATION_PLAN.md` – human build plan.
- `docs/AGENT_WORKPLAN.md` – AI/agent‑oriented plan (also useful to humans).

---

### 8. Working With Git & CI

- **Branching**
  - Feature branches from `develop` (or `main` if agreed).
  - Keep changes reasonably scoped: one feature or bugfix per PR.

- **Before pushing**
  - Run `make check` and relevant `make test-*` targets.
  - Ensure `flutter pub run build_runner` has been run if you changed Dart models or Riverpod annotations; CI will fail if generated files differ.

- **PR expectations**
  - CI green (Rust/Python/web/mobile).
  - Tests for new behavior whenever possible (Rust, web, or mobile).
  - No new warnings from Clippy, `ruff`, or TypeScript.

---

### 9. Getting Help

- Architecture & big picture: `docs/ARCHITECTURE.md`, `docs/ADR-*`.
- API contracts: Rust handlers (`backend/monolith/src/routes`) and web/mobile API clients.
- If something doesn’t build:
  - check that infra is up (`make infra-up`),
  - check DB migrations (`make db-migrate`),
  - run `cargo check` / `npm run check` / `flutter analyze` in the respective sub‑project.

Welcome aboard, and please keep this document up to date when you discover missing steps or better workflows.

