# Oolimpica — Step-by-Step Implementation Plan (TDD)

> **Version:** 0.2.0  
> **Date:** 2026-02-06  
> **Development discipline:** Test-Driven Development (Red-Green-Refactor)  
> **Basis:** [ARCHITECTURE.md](ARCHITECTURE.md), ADRs 001–006  
> **Assumption:** 2-week sprints, team of 3–5 engineers (mixed Rust/Python/Frontend)

---

## TDD as the Development Discipline

Every line of production code in Oolimpica is written in response to a failing test. This is not aspirational — it is the governing principle of the project.

### The Red-Green-Refactor Cycle

```
┌──────────────────────────────────────────────────────────────────┐
│                                                                  │
│   RED                    GREEN                   REFACTOR        │
│   ┌────────────────┐    ┌────────────────┐    ┌────────────────┐ │
│   │ Write a test   │    │ Write minimum  │    │ Clean up code  │ │
│   │ that describes │───▶│ code to make   │───▶│ while keeping  │ │
│   │ desired        │    │ the test pass  │    │ all tests      │ │
│   │ behavior       │    │                │    │ green          │ │
│   └────────────────┘    └────────────────┘    └────────────────┘ │
│   Test FAILS             Test PASSES           Tests still PASS  │
│                                                                  │
│   ◄──────────────── repeat for next behavior ──────────────────► │
└──────────────────────────────────────────────────────────────────┘
```

### What This Means in Practice

1. **No production code without a failing test.** Before implementing a function, write a test that calls it and asserts the expected behavior. The test must fail first.
2. **Tests are the specification.** A new engineer (or LLM agent) understands what a module does by reading its test names: `test_register_with_valid_email_creates_user`, `test_register_with_duplicate_email_returns_conflict`.
3. **Sprint structure is test-first.** Every sprint section below is organized as:
   - **RED:** Tests to write (the specification)
   - **GREEN:** Implementation to make them pass
   - **REFACTOR:** Cleanup and integration
4. **Coverage is enforced.** Business logic: 90%+ coverage. Repositories: 80%+. Handlers: 80%+. Measured by `cargo tarpaulin` (Rust), `coverage.py` (Python), `c8` (frontend).

### Test Levels

| Level | What | Tool | When |
|-------|------|------|------|
| **Unit** | Pure business logic, state machines, scoring, validation | `#[test]`, `#[tokio::test]`, Vitest | Every function |
| **Integration** | Database queries, repository implementations | `#[sqlx::test]`, `testcontainers-rs`, pytest | Every repository method |
| **API** | HTTP request/response cycle, auth middleware | `axum::test`, `httpx.AsyncClient`, Supertest | Every endpoint |
| **Contract** | Cross-module event emission/consumption | Custom test harness | Every module boundary |
| **E2E** | Full user flows through the UI | Playwright, Flutter integration tests | Every user story |
| **Property** | Determinism, invariants (scoring, IR) | `proptest`, `quickcheck` | Scoring, IR bytecode |
| **Performance** | SLA compliance (p95 < 1s, throughput) | `criterion`, k6 | After feature complete |

---

## Overview

The plan is organized into **4 milestones** across approximately **7 months**:

| Milestone | Sprints | Duration | Outcome |
|-----------|---------|----------|---------|
| **M0: Foundation** | 0 | 2 weeks | Dev environment, CI, infra, schemas, **test infrastructure** — the team can build, test, and deploy |
| **M1: Core MVP** | 1–7 | 14 weeks | Auth + Activity Designer + Live Tracking + Scoring — the two killer modes work end-to-end |
| **M2: Social & Moderation** | 8–10 | 6 weeks | Communities, groups, feeds, forums, messaging, moderation — a usable social platform |
| **M3: Polish & Scale Prep** | 11–13 | 6 weeks | Analytics, coach, Strava import, offline maps, load testing, production hardening |

Each milestone produces a **deployable, testable increment** with full test suite. No big-bang integration.

```
Month:  1        2        3        4        5        6        7
        ├────────┼────────┼────────┼────────┼────────┼────────┤
        │  M0    │     M1: Core MVP         │  M2: Social    │ M3: Polish
        │ Found. │                           │  & Moderation  │ & Scale
        │        │                           │                │
        │ infra  │ auth→designer→tracking→   │ social→feed→   │ analytics
        │ CI/CD  │ scoring→presets           │ forum→msg→mod  │ coach,maps
        │ schema │                           │                │ load test
        │ TEST   │                           │                │
        │ INFRA  │                           │                │
```

---

## Milestone 0: Foundation (Sprint 0 — 2 weeks)

**Goal:** Every engineer can clone the repo, run `make infra-up && make backend-build && make test`, and deploy to staging. Zero feature code, but the skeleton compiles, the test infrastructure works, and the pipeline is green.

### Step 0.1 — Local development environment (Days 1–3)

| Task | Owner | Details |
|------|-------|---------|
| Verify Docker Compose | DevOps | Start PostgreSQL+PostGIS+TimescaleDB, Redis, NATS, Meilisearch, MinIO with `make infra-up`. Add a healthcheck script. |
| Create database schemas | Backend | Run `make db-create` to create all 17 schemas. |
| Verify Cargo workspace compiles | Backend | `cd backend && cargo check` — all crates compile (stubs). |
| Python service skeleton | Backend | `cd services && uv sync --all-extras` — FastAPI stubs. `uv run pytest` passes (empty test suite). |
| Frontend skeleton | Frontend | `cd frontend/web && npm ci && npm run dev` — Nuxt 4 app runs. |

### Step 0.2 — Test infrastructure (Days 3–6) ← NEW

| Task | Details |
|------|---------|
| **Rust test dependencies** | Add to workspace `Cargo.toml`: `testcontainers = "0.21"` (for spinning up PostgreSQL+PostGIS+TimescaleDB in tests), `wiremock = "0.6"` (HTTP mocking), `proptest = "1"` (property-based testing), `criterion = "0.5"` (benchmarks), `cargo-tarpaulin` (coverage). |
| **Test database setup** | Create `backend/tests/common/mod.rs` with helper to spin up test database (testcontainers), apply migrations, and return a `PgPool`. Alternatively, configure `sqlx::test` with a shared test database URL. |
| **`make test` target** | `Makefile` target that runs: Rust tests (`cargo test --all-targets`), Python tests (`uv run pytest`), web unit tests (`npm run test:unit`), and mobile tests (`flutter test`). Single command, all tests. |
| **`make coverage` target** | _(Future enhancement)_ Would run `cargo tarpaulin --workspace --out html` + Python coverage + web coverage (c8). Not yet wired into this repo. |
| **CI test gates** | `.github/workflows/ci.yml` currently runs: `cargo fmt`, `cargo clippy`, `cargo test --all-targets` for Rust; `ruff`, `mypy`, `pytest` for Python; `npm run lint`, `npm run check`, `npm run test:unit`, `npm run test:e2e`, `npm run build` for the web; `flutter analyze` and `flutter test` for mobile. Coverage and Docker image checks remain future work. |
| **Frontend test setup** | Install Vitest, Vue Test Utils, Playwright, MSW (Mock Service Worker) in `frontend/web/`. Write a smoke test: app loads, renders title. |
| **Python test setup** | Configure `pytest` with `pytest-asyncio`, `httpx` (TestClient), `factory_boy`. Write smoke test: FastAPI app starts. |
| **Test data factories** | Create `backend/tests/common/factories.rs` with functions: `a_valid_user()`, `a_valid_activity()`, `a_valid_tracking_point()`. These produce test data with sensible defaults, unique IDs (UUIDv7). |
| **Test naming convention doc** | Add to `.cursor/rules/rust.md` (done): `test_{action}_when_{condition}_then_{expected_outcome}`. |

### Step 0.3 — CI/CD pipeline (Days 5–8)

| Task | Details |
|------|---------|
| GitHub Actions | CI workflow: `cargo fmt`, `cargo clippy`, `cargo test --workspace`, `cargo tarpaulin` for Rust; `ruff`, `mypy`, `pytest --cov` for Python; `npm run lint`, `npm run check`, `npm run test:unit`, `npm run build` for frontend. |
| **Coverage gates** | CI fails if overall coverage drops below 70% (relaxed initially, tightened to 80% by M1). |
| Docker images | Multi-stage builds for monolith, gateways, Python services. Verify they build in CI. |
| Staging deployment | Minimal k3s cluster. Deploy stubs. Verify health checks. |

### Step 0.4 — Shared libraries with tests (Days 6–10)

Each shared library is built TDD:

#### `ool-common` (RED → GREEN → REFACTOR)

**RED — Write these tests first:**

```rust
// tests/config_tests.rs
#[test] fn test_config_loads_from_env_vars() { ... }
#[test] fn test_config_returns_error_when_required_var_missing() { ... }
#[test] fn test_config_has_sensible_defaults_for_optional_vars() { ... }

// tests/error_tests.rs
#[test] fn test_not_found_returns_404() { ... }
#[test] fn test_unauthorized_returns_401() { ... }
#[test] fn test_validation_error_returns_422() { ... }
#[test] fn test_internal_error_returns_500_without_leaking_details() { ... }

// tests/health_tests.rs
#[tokio::test] async fn test_healthz_returns_200_with_status_json() { ... }
#[tokio::test] async fn test_healthz_includes_service_name_and_version() { ... }
```

**GREEN:** Implement `config.rs`, `error.rs`, `health.rs`, `telemetry.rs` until all tests pass.

**REFACTOR:** Clean up, add doc comments.

#### `ool-domain`

**RED:** Write unit tests for any type that has methods (state machine transitions, validation):

```rust
#[test] fn test_activity_state_draft_can_transition_to_published() { ... }
#[test] fn test_activity_state_draft_cannot_transition_to_active() { ... }
#[test] fn test_user_id_display_format() { ... }
```

**GREEN:** Implement domain types with their `impl` blocks.

#### `ool-events`

**RED:**

```rust
#[tokio::test] async fn test_publish_event_is_received_by_subscriber() { ... }
#[tokio::test] async fn test_subscriber_only_receives_matching_event_type() { ... }
#[tokio::test] async fn test_event_envelope_has_timestamp_and_id() { ... }
```

**GREEN:** Implement `tokio::broadcast` event bus.

#### `ool-db`

**RED:**

```rust
#[sqlx::test] async fn test_pool_connects_to_database(pool: PgPool) { ... }
#[sqlx::test] async fn test_migration_runner_applies_all_migrations(pool: PgPool) { ... }
```

**GREEN:** Implement pool wrapper and migration runner.

### Step 0.5 — Protobuf definitions (Days 8–10)

| Task | Details |
|------|---------|
| Finalize `.proto` files | `activity.proto`, `tracking.proto`, `scoring.proto`, `oracle.proto`, `designer.proto`. |
| Code generation | Set up `tonic-build` in Rust and `grpc_tools.protoc` in Python. |
| **Proto compilation test** | CI step that verifies generated code compiles (Rust) and imports (Python). |

**Milestone 0 exit criteria:**
- [ ] `make infra-up && make test` passes locally for every engineer
- [ ] CI pipeline is green with coverage reporting
- [ ] Test infrastructure works: `#[sqlx::test]` runs against real DB, testcontainers work, Playwright runs
- [ ] All domain types and shared traits are defined and documented
- [ ] Test factories produce valid test data
- [ ] Coverage baseline is established (will be near 100% for the few things implemented)

---

## Milestone 1: Core MVP (Sprints 1–7, ~14 weeks)

**Goal:** A user can register, log in, create an Activity via the Wizard, track a GPS workout, and see a score. The two killer modes work end-to-end. **Every feature is built test-first.**

### Sprint 1: Authentication & User Management

#### RED Phase — Write These Tests First

**Backend unit tests:**

```rust
// ool-auth/tests/password_tests.rs
#[test] fn test_argon2id_hash_is_verifiable() { ... }
#[test] fn test_argon2id_hash_is_not_plaintext() { ... }
#[test] fn test_different_passwords_produce_different_hashes() { ... }

// ool-auth/tests/jwt_tests.rs
#[test] fn test_jwt_encode_contains_user_id_and_roles() { ... }
#[test] fn test_jwt_decode_extracts_claims() { ... }
#[test] fn test_expired_jwt_returns_error() { ... }
#[test] fn test_tampered_jwt_returns_error() { ... }
#[test] fn test_jwt_signed_with_wrong_key_is_rejected() { ... }

// ool-auth/tests/totp_tests.rs
#[test] fn test_totp_secret_generates_valid_uri() { ... }
#[test] fn test_totp_verify_with_current_code_succeeds() { ... }
#[test] fn test_totp_verify_with_wrong_code_fails() { ... }
#[test] fn test_totp_verify_with_reused_code_fails() { ... }
```

**Backend integration tests:**

```rust
// ool-auth/tests/registration_integration.rs
#[sqlx::test] async fn test_register_with_valid_email_creates_user(pool: PgPool) { ... }
#[sqlx::test] async fn test_register_with_duplicate_email_returns_conflict(pool: PgPool) { ... }
#[sqlx::test] async fn test_register_with_weak_password_returns_validation_error(pool: PgPool) { ... }
#[sqlx::test] async fn test_register_stores_argon2id_hash_not_plaintext(pool: PgPool) { ... }
#[sqlx::test] async fn test_register_emits_user_registered_event(pool: PgPool) { ... }

// ool-auth/tests/login_integration.rs
#[sqlx::test] async fn test_login_with_correct_credentials_returns_tokens(pool: PgPool) { ... }
#[sqlx::test] async fn test_login_with_wrong_password_returns_invalid_credentials(pool: PgPool) { ... }
#[sqlx::test] async fn test_login_with_nonexistent_email_returns_invalid_credentials(pool: PgPool) { ... }
#[sqlx::test] async fn test_login_with_unverified_email_returns_email_not_verified(pool: PgPool) { ... }
#[sqlx::test] async fn test_login_creates_audit_log_entry(pool: PgPool) { ... }
#[sqlx::test] async fn test_failed_login_creates_audit_log_entry(pool: PgPool) { ... }

// ool-auth/tests/session_integration.rs
#[sqlx::test] async fn test_refresh_token_rotation_invalidates_old_token(pool: PgPool) { ... }
#[sqlx::test] async fn test_refresh_with_revoked_token_fails(pool: PgPool) { ... }
#[sqlx::test] async fn test_totp_rate_limit_after_5_failed_attempts(pool: PgPool) { ... }
```

**Backend API tests:**

```rust
// ool-auth/tests/api_tests.rs
#[tokio::test] async fn test_post_register_returns_201_with_user_id() { ... }
#[tokio::test] async fn test_post_register_with_invalid_json_returns_422() { ... }
#[tokio::test] async fn test_post_login_returns_tokens() { ... }
#[tokio::test] async fn test_protected_endpoint_without_jwt_returns_401() { ... }
#[tokio::test] async fn test_protected_endpoint_with_valid_jwt_returns_200() { ... }
```

**IAM tests:**

```rust
// ool-iam/tests/abac_tests.rs
#[test] fn test_individual_can_create_activity() { ... }
#[test] fn test_individual_cannot_delete_other_users_activity() { ... }
#[test] fn test_owner_can_manage_own_community() { ... }
#[test] fn test_owner_cannot_manage_other_community() { ... }
#[test] fn test_moderator_can_perform_delegated_actions() { ... }
#[test] fn test_moderator_cannot_exceed_delegated_scope() { ... }
#[test] fn test_tech_support_can_access_any_resource() { ... }
```

**Audit tests:**

```rust
// ool-audit/tests/audit_tests.rs
#[sqlx::test] async fn test_audit_entry_is_append_only(pool: PgPool) { ... }
#[sqlx::test] async fn test_audit_entry_captures_user_ip_device(pool: PgPool) { ... }
#[sqlx::test] async fn test_audit_entries_are_queryable_by_user_and_type(pool: PgPool) { ... }
```

**Frontend tests:**

```typescript
// frontend/web/src/routes/register/__tests__/register.test.ts
test('registration form validates email format')
test('registration form rejects weak passwords')
test('registration form submits to API and redirects on success')
test('registration form displays server error messages')

// frontend/web/src/routes/login/__tests__/login.test.ts
test('login form submits credentials')
test('login form shows TOTP step after password success')
test('login form stores JWT in auth store on success')

// frontend/web/tests/auth-flow.test.ts (Playwright E2E)
test('full flow: register → verify → login → TOTP → dashboard')
```

#### GREEN Phase — Implement Until All Tests Pass

**Backend (`ool-auth`, `ool-iam`, `ool-audit`):**

| Task | Details |
|------|---------|
| User registration | Email + password (Argon2id hash). Store in `auth.users` and `auth.credentials`. |
| Email verification | Generate verification token, send via email (stub/Mailpit in dev). |
| Login flow | Email + password → verify → issue JWT (Ed25519 signed). Access token (15min) + refresh token (7d). |
| TOTP setup | Generate secret, display QR URI. Verify code. Store in `auth.totp_secrets`. |
| TOTP login challenge | After password, require TOTP. Rate-limit failed attempts. |
| Session management | Store sessions in Redis with device fingerprint. Refresh rotation. |
| Audit log | `ool-audit`: append-only insert for login, registration, failed attempts. |
| Baseline ABAC | `ool-iam`: `can(subject, action, resource, context)`. Seed basic policies. |
| API Gateway auth middleware | JWT verification middleware for axum. |

**Frontend (Vue 3 / Nuxt 3):**

| Task | Details |
|------|---------|
| Registration page | Form: email, password, confirm. Call `POST /api/v1/auth/register`. |
| Login page | Email, password → TOTP step. Store JWT. |
| TOTP setup page | Display QR code, verify code entry. |
| Auth store | Pinia store for current user, JWT refresh logic, Nuxt route middleware auth guards. |

#### REFACTOR Phase

- Review test coverage (`cargo tarpaulin -p ool-auth`). Must be ≥90% for service.rs.
- Add edge-case tests discovered during implementation (e.g., Unicode in email, very long passwords).
- Add contract test: "auth issues JWT → middleware accepts it correctly."
- Clean up: extract common patterns, ensure consistent error messages.

---

### Sprint 2: Activity Domain & IR Foundation

#### RED Phase

**IR Bytecode tests (property-based for determinism):**

```rust
// ool-ir/tests/bytecode_tests.rs
#[test] fn test_push_const_and_return() { ... }
#[test] fn test_arithmetic_add_two_numbers() { ... }
#[test] fn test_arithmetic_subtract() { ... }
#[test] fn test_arithmetic_multiply() { ... }
#[test] fn test_arithmetic_divide() { ... }
#[test] fn test_division_by_zero_returns_error() { ... }
#[test] fn test_distance_divided_by_time_scoring() { ... }
#[test] fn test_filter_events_by_condition() { ... }
#[test] fn test_aggregation_sum_over_events() { ... }
#[test] fn test_aggregation_avg_over_empty_events_returns_zero() { ... }
#[test] fn test_stack_underflow_detected_at_validation() { ... }
#[test] fn test_too_many_instructions_rejected() { ... }

// ool-ir/tests/determinism_tests.rs (property-based)
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_same_ir_same_events_always_same_score(
        seed in any::<u64>()
    ) {
        // Generate deterministic IR and events from seed
        // Evaluate 100 times
        // All results must be identical
    }
}

// ool-ir/tests/compiler_tests.rs
#[test] fn test_wizard_answers_for_individual_bike_ride_compile_to_valid_ir() { ... }
#[test] fn test_compiled_ir_has_correct_schema_version() { ... }
#[test] fn test_ir_round_trip_serialize_deserialize() { ... }
#[test] fn test_ir_validation_rejects_invalid_schema() { ... }
#[test] fn test_ir_validation_rejects_unbounded_bytecode() { ... }
```

**Activity lifecycle tests:**

```rust
// ool-activity/tests/lifecycle_tests.rs
#[test] fn test_new_activity_starts_as_draft() { ... }
#[test] fn test_draft_can_be_published() { ... }
#[test] fn test_published_can_be_activated() { ... }
#[test] fn test_active_can_be_completed() { ... }
#[test] fn test_completed_can_be_archived() { ... }
#[test] fn test_draft_cannot_be_activated_directly() { ... }
#[test] fn test_archived_cannot_be_published() { ... }
#[test] fn test_completed_cannot_be_activated() { ... }

// ool-activity/tests/crud_tests.rs
#[sqlx::test] async fn test_create_activity_stores_definition_and_ir(pool: PgPool) { ... }
#[sqlx::test] async fn test_get_activity_by_id(pool: PgPool) { ... }
#[sqlx::test] async fn test_list_activities_with_sport_filter(pool: PgPool) { ... }
#[sqlx::test] async fn test_list_activities_with_type_filter(pool: PgPool) { ... }
#[sqlx::test] async fn test_preset_seeding_creates_default_activities(pool: PgPool) { ... }
```

#### GREEN Phase

| Task | Details |
|------|---------|
| Activity IR format | `ActivityIR` struct, `schema_version`, `Serialize`/`Deserialize`. |
| Scoring bytecode | Stack-machine instruction set + evaluator with CPU/memory limits. |
| IR compiler: Wizard path | `WizardAnswers → ActivityIR` compilation. |
| IR validation | Schema validation, static analysis, resource checks. |
| Activity CRUD | Create draft, get, update, publish. Store definition + IR. |
| Preset library | Seed 4-5 presets with pre-compiled IR. |

#### REFACTOR Phase

- Run property-based tests 10K iterations for bytecode determinism.
- Add benchmark: `criterion` for bytecode evaluation of complex scoring formulas.
- Contract test: Activity created → IR stored → IR loadable and evaluable.

---

### Sprint 3: Activity Designer — Wizard UI

#### RED Phase

**Frontend tests (Vitest + Playwright):**

```typescript
// Unit tests
test('wizard advances to next step when current step is valid')
test('wizard prevents advancing when current step has validation errors')
test('wizard step 1: sport selection requires a sport')
test('wizard step 3: group type requires min/max participants')
test('wizard step 6: bounded time requires start and end dates')
test('wizard step 8: scoring requires at least one parameter')
test('wizard state persists to IndexedDB on every step change')
test('wizard state restores from IndexedDB on page load')
test('wizard "Save as Draft" sends correct payload to API')
test('wizard "Publish" sends correct payload to API')

// E2E tests (Playwright)
test('complete wizard flow from sport selection to publish')
test('wizard resumes after page refresh (offline persistence)')
test('wizard displays validation errors inline')
```

**Backend tests:**

```rust
// ool-designer/tests/wizard_api_tests.rs
#[tokio::test] async fn test_wizard_start_returns_session_id() { ... }
#[tokio::test] async fn test_wizard_step_validates_and_returns_next_defaults() { ... }
#[tokio::test] async fn test_wizard_complete_creates_activity_with_ir() { ... }
#[tokio::test] async fn test_wizard_complete_with_incomplete_steps_returns_error() { ... }
#[tokio::test] async fn test_preset_fork_copies_activity_as_new_draft() { ... }
#[tokio::test] async fn test_preset_fork_sets_parent_id() { ... }
```

#### GREEN Phase

Implement wizard UI components + designer backend API.

#### REFACTOR Phase

- Ensure all wizard steps have both unit and E2E coverage.
- Test mobile responsiveness with Playwright viewport configuration.

---

### Sprint 4: Database Migrations & Tracking Foundation

#### RED Phase

```rust
// backend/tests/migration_tests.rs (integration)
#[tokio::test] async fn test_all_migrations_apply_to_fresh_database() { ... }
#[tokio::test] async fn test_tracking_points_is_timescaledb_hypertable() { ... }
#[tokio::test] async fn test_maps_routes_has_geometry_column() { ... }
#[tokio::test] async fn test_group_closure_table_exists() { ... }
#[tokio::test] async fn test_all_foreign_keys_are_valid() { ... }
#[tokio::test] async fn test_migrations_are_idempotent() { ... }

// ool-tracking/tests/file_parser_tests.rs (unit — no DB needed)
#[test] fn test_parse_gpx_extracts_all_points() { ... }
#[test] fn test_parse_gpx_with_heart_rate_extension() { ... }
#[test] fn test_parse_fit_extracts_all_points() { ... }
#[test] fn test_parse_tcx_extracts_all_points() { ... }
#[test] fn test_parse_invalid_file_returns_error() { ... }
#[test] fn test_parse_gpx_with_10k_points_under_2_seconds() { ... }

// ool-tracking/tests/ingestion_tests.rs (integration)
#[sqlx::test] async fn test_store_tracking_point(pool: PgPool) { ... }
#[sqlx::test] async fn test_reject_duplicate_point(pool: PgPool) { ... }
#[sqlx::test] async fn test_reject_point_with_invalid_coordinates(pool: PgPool) { ... }
#[sqlx::test] async fn test_bulk_insert_1000_points_under_1_second(pool: PgPool) { ... }
#[sqlx::test] async fn test_upload_gpx_file_stores_all_points(pool: PgPool) { ... }
```

#### GREEN Phase

| Task | Details |
|------|---------|
| All schema migrations | SQL for all schemas used so far. |
| TimescaleDB hypertable | `tracking.tracking_points` with 1-hour chunks. |
| PostGIS setup | Geometry columns for routes and geofences. |
| File parsers | GPX, FIT, TCX → `Vec<TrackingPoint>`. |
| HTTP upload endpoint | `POST /api/v1/tracking/upload` — multipart → parse → validate → bulk-insert. |
| Tracking session API | Start, get, complete sessions. |

#### REFACTOR Phase

- Add property-based test: any valid GPX file round-trips through parse → serialize.
- Benchmark bulk insert: `criterion` test for TimescaleDB throughput.

---

### Sprint 5: Realtime Gateway & Live Tracking

#### RED Phase

```rust
// ool-rt-gateway/tests/websocket_tests.rs
#[tokio::test] async fn test_ws_upgrade_with_valid_jwt_succeeds() { ... }
#[tokio::test] async fn test_ws_upgrade_without_jwt_returns_401() { ... }
#[tokio::test] async fn test_ws_upgrade_with_expired_jwt_returns_401() { ... }
#[tokio::test] async fn test_tracking_point_via_ws_is_published_to_nats() { ... }
#[tokio::test] async fn test_nats_message_reaches_subscribed_ws_client() { ... }
#[tokio::test] async fn test_rate_limiter_drops_excess_messages() { ... }
#[tokio::test] async fn test_heartbeat_keeps_connection_alive() { ... }
#[tokio::test] async fn test_disconnected_client_can_reconnect() { ... }

// ool-tracking/tests/realtime_integration.rs
#[tokio::test] async fn test_point_received_via_ws_is_stored_in_db() { ... }
#[tokio::test] async fn test_point_normalization_and_validation() { ... }
#[tokio::test] async fn test_batch_writer_flushes_to_timescaledb() { ... }
```

**Mobile tests (Flutter):**

```dart
// test/tracking/gps_service_test.dart
test('GPS service captures coordinates at 1Hz')
test('GPS service stores points in local SQLite when offline')
test('GPS service syncs buffered points when connection restored')
test('GPS service reduces frequency when stationary')
```

#### GREEN Phase

| Task | Details |
|------|---------|
| RT Gateway | WebSocket upgrade + JWT auth + per-connection actor + heartbeat/keepalive. |
| NATS integration | Publish validated points to `ool.tracking.{activity_id}`. |
| Batch writer | Consume from NATS → batch-insert to TimescaleDB. |
| Realtime fanout | Gateway subscribes for spectators, fans out NATS to WebSocket. |
| Backpressure | Per-device and per-activity rate limiting. |
| Flutter GPS service | Background GPS capture, SQLite buffer, WebSocket sync. |

#### REFACTOR Phase

- Contract test: tracking point → NATS → scoring engine receives it.
- Load test stub: k6 script with 100 concurrent WebSocket connections, 1 point/sec.

---

### Sprint 6: Maps & Route Tracking

#### RED Phase

```rust
// ool-maps/tests/route_tests.rs
#[sqlx::test] async fn test_create_route_stores_geojson(pool: PgPool) { ... }
#[sqlx::test] async fn test_get_route_returns_geojson(pool: PgPool) { ... }
#[sqlx::test] async fn test_create_geofence_stores_polygon(pool: PgPool) { ... }
#[sqlx::test] async fn test_route_accuracy_within_50m_high_score(pool: PgPool) { ... }
#[sqlx::test] async fn test_route_accuracy_outside_500m_low_score(pool: PgPool) { ... }
#[sqlx::test] async fn test_checkpoint_detection_within_20m(pool: PgPool) { ... }
#[sqlx::test] async fn test_checkpoint_detection_outside_50m_not_triggered(pool: PgPool) { ... }
```

**Frontend tests:**

```typescript
// Vitest
test('MapLibre renders base map tiles')
test('route editor produces valid GeoJSON LineString')
test('live tracking view connects to WebSocket')
test('live tracking view updates marker positions')

// Playwright E2E
test('draw route on map and save')
test('live tracking shows moving participant on map')
```

#### GREEN Phase

| Task | Details |
|------|---------|
| Route CRUD | GeoJSON → PostGIS, return GeoJSON. |
| Geofence CRUD | GeoJSON Polygon → PostGIS. |
| Route accuracy | Fréchet/Hausdorff distance via PostGIS. |
| Checkpoint detection | `ST_DWithin` proximity check. |
| Tile serving | OSM tiles (proxy or PMTiles). |
| MapLibre integration | Base map, route editor, live tracking view. |

#### REFACTOR Phase

- Add property-based test: any valid route + track pair produces accuracy between 0.0 and 1.0.
- Benchmark: route accuracy computation for track with 10K points.

---

### Sprint 7: Scoring Engine & Activity Execution

#### RED Phase

```rust
// ool-scoring/tests/scoring_tests.rs
#[tokio::test] async fn test_individual_score_updates_with_each_point() { ... }
#[tokio::test] async fn test_group_leaderboard_sorted_by_score() { ... }
#[tokio::test] async fn test_leaderboard_ties_broken_by_time() { ... }
#[tokio::test] async fn test_replay_from_event_log_produces_identical_scores() { ... }
#[tokio::test] async fn test_empty_event_log_produces_zero_score() { ... }

// ool-oracle/tests/oracle_tests.rs
#[sqlx::test] async fn test_registered_oracle_can_submit_valid_message(pool: PgPool) { ... }
#[sqlx::test] async fn test_unregistered_oracle_is_rejected(pool: PgPool) { ... }
#[sqlx::test] async fn test_invalid_oracle_message_schema_rejected(pool: PgPool) { ... }
#[sqlx::test] async fn test_oracle_message_routes_to_scoring(pool: PgPool) { ... }
```

**End-to-end flow tests (the "big" tests):**

```rust
// backend/tests/e2e/full_activity_flow.rs
#[tokio::test]
async fn test_full_individual_activity_lifecycle() {
    // 1. Register user
    // 2. Create activity from preset (Wizard path)
    // 3. Publish activity
    // 4. Start activity instance
    // 5. Send 10 tracking points via WebSocket
    // 6. Verify scores computed correctly
    // 7. Complete activity
    // 8. Verify result available
}
```

#### GREEN Phase

| Task | Details |
|------|---------|
| Scoring engine | Load IR → subscribe NATS → evaluate bytecode → publish score updates. |
| Leaderboard | Redis sorted set, update on score change, serve via REST. |
| Event log replay | Replay from JetStream → recompute scores → verify idempotency. |
| Activity lifecycle | Start, join/leave, complete, generate result. |
| Oracle ingestion | Validate against IR schema, publish to NATS. |
| UI | Execution view (live map + leaderboard), result view. |

#### REFACTOR Phase

- Run full E2E test with realistic data volumes (1K tracking points).
- Property-based: replay scoring is deterministic regardless of input order.
- Coverage check: `cargo tarpaulin --workspace` — all core modules ≥80%.

**Milestone 1 exit criteria:**
- [ ] All tests pass: `make test` is green
- [ ] Full E2E test: register → login → create activity → track → score → complete
- [ ] Coverage: ≥80% across core crates (`ool-auth`, `ool-ir`, `ool-activity`, `ool-tracking`, `ool-scoring`)
- [ ] Property-based: scoring determinism verified with 10K iterations
- [ ] CI is green, staging deployment works
- [ ] Offline tracking records data and syncs when online (mobile)

---

## Milestone 2: Social & Moderation (Sprints 8–10, ~6 weeks)

### Sprint 8: Communities, Groups & Social Graph

#### RED Phase

```rust
// ool-social/tests/hierarchy_tests.rs
#[sqlx::test] async fn test_create_community_with_owner(pool: PgPool) { ... }
#[sqlx::test] async fn test_create_group_containing_communities(pool: PgPool) { ... }
#[sqlx::test] async fn test_create_nested_groups_up_to_depth_16(pool: PgPool) { ... }
#[sqlx::test] async fn test_depth_exceeding_255_is_rejected(pool: PgPool) { ... }
#[sqlx::test] async fn test_cycle_detection_prevents_a_contains_b_contains_a(pool: PgPool) { ... }
#[sqlx::test] async fn test_cycle_detection_prevents_indirect_cycle(pool: PgPool) { ... }
#[sqlx::test] async fn test_recursive_member_query(pool: PgPool) { ... }
#[sqlx::test] async fn test_ancestor_query(pool: PgPool) { ... }
#[sqlx::test] async fn test_membership_check_through_nested_groups(pool: PgPool) { ... }
#[sqlx::test] async fn test_owner_can_add_remove_members(pool: PgPool) { ... }
#[sqlx::test] async fn test_moderator_delegation(pool: PgPool) { ... }
```

#### GREEN Phase

Implement community CRUD, group CRUD, closure table, hierarchy enforcement, membership management, moderator delegation.

#### REFACTOR Phase

- Property-based: no hierarchy operation creates a cycle (random operation sequences).
- Performance test: recursive member query on 1000-member group.

---

### Sprint 9: Feed, Forum & Messaging

#### RED Phase

Write tests for publication creation, feed generation (fan-out-on-write and fan-out-on-read), forum threading, messaging, media upload, notifications.

#### GREEN Phase

Implement `ool-feed`, `ool-forum`, `ool-messaging`, `ool-media`, `ool-notification`.

#### REFACTOR Phase

- Contract test: activity completed → feed entry created → feed query returns it.
- E2E (Playwright): post activity result → appears in community feed.

---

### Sprint 10: Moderation & Support

#### RED Phase

Write tests for content reporting, L1/L2 moderation flows, MCP moderation stub, proactive moderation, support ticketing.

#### GREEN Phase

Implement `ool-moderation`, `ool-moderation-mcp` (Python), `ool-support`, Support UI.

#### REFACTOR Phase

- E2E: report content → moderator reviews → action taken → audit logged.

**Milestone 2 exit criteria:**
- [ ] All tests pass including social hierarchy property tests
- [ ] E2E: community creation → post activity result → appears in feed → messaging works
- [ ] Moderation flow: report → review → action → audit
- [ ] Coverage: ≥80% on new crates

---

## Milestone 3: Polish & Scale Prep (Sprints 11–13, ~6 weeks)

### Sprint 11: Activity Designer — Visual Editor & DSL

#### RED Phase

Write tests for visual editor API, IR compilation from visual graph, Starlark DSL runtime, DSL → IR compilation, version management.

Key test:

```rust
// ool-ir/tests/dsl_compiler_tests.rs
#[test] fn test_starlark_source_compiles_to_valid_ir() { ... }
#[test] fn test_starlark_with_syntax_error_returns_compile_error() { ... }
#[test] fn test_starlark_with_infinite_loop_is_terminated() { ... }
#[test] fn test_starlark_cannot_access_filesystem() { ... }
#[test] fn test_starlark_cannot_make_network_calls() { ... }
```

#### GREEN Phase

Implement visual editor, DSL runtime, version management, Monaco editor UI.

---

### Sprint 12: Analytics, Coach & Integrations

#### RED Phase

Write tests for analytics computations (pace, speed distribution, HR zones, elevation), comparison API, coach recommendations, Strava import.

```python
# tests/test_analytics.py
def test_compute_pace_from_tracking_data(): ...
def test_compute_speed_distribution(): ...
def test_compare_two_activities_returns_diff(): ...

# tests/test_strava_import.py
def test_strava_oauth_flow(): ...
def test_import_activity_creates_tracking_session(): ...
def test_import_gpx_stream_from_strava(): ...
```

#### GREEN Phase

Implement Python analytics, coach, and Strava integration services.

---

### Sprint 13: Offline Hardening, Load Testing & Production Prep

#### RED Phase

```rust
// backend/tests/sync_tests.rs
#[tokio::test] async fn test_offline_sync_handshake() { ... }
#[tokio::test] async fn test_offline_push_changes_to_server() { ... }
#[tokio::test] async fn test_offline_pull_changes_from_server() { ... }
#[tokio::test] async fn test_conflict_resolution_last_write_wins() { ... }
```

**Load test specs (k6):**

```javascript
// k6/websocket-load.js
// Scenario: 10K concurrent WebSocket connections, 1 point/sec
// Assert: p95 latency < 500ms, 0 errors

// k6/api-load.js
// Scenario: 1K concurrent API requests (mix of reads/writes)
// Assert: p95 latency < 200ms, error rate < 0.1%
```

#### GREEN Phase

| Task | Details |
|------|---------|
| Offline sync protocol | Full sync: handshake → push → pull. LWW conflict resolution. Bandwidth-adaptive batching. |
| Service Worker | Workbox for offline caching. IndexedDB for cached data. |
| Load testing | k6 scripts. Profile and optimize. |
| Connection scaling | 3 RT Gateway instances, 50K connections per instance. |
| Database tuning | PgBouncer, TimescaleDB chunk tuning, index optimization. |
| Security audit | `cargo audit`, `pip audit`, OWASP top 10 review, auth flow pentest. |
| Observability | Prometheus + Grafana dashboards, Loki logs, Jaeger tracing. |
| Production deployment | Kubernetes manifests, TLS, CDN, DNS. |

**Milestone 3 exit criteria:**
- [ ] All three Designer interfaces work (Wizard, Visual, DSL) with full test suites
- [ ] Offline tracking and offline Designer work end-to-end
- [ ] Analytics shows post-activity analysis with charts
- [ ] Load test: 10K concurrent connections with p95 < 500ms
- [ ] All test suites pass: `make test` green
- [ ] Coverage: ≥80% workspace-wide
- [ ] Property-based tests: 10K+ iterations on scoring, IR, hierarchy
- [ ] Monitoring dashboards active
- [ ] Production deployment checklist complete

---

## Dependency Graph

```
ool-common ──────┐
ool-domain ──────┤
ool-events ──────┼──► ool-auth ──────────┐
ool-db ──────────┘    ool-iam ───────────┤
                      ool-audit ─────────┤
                                         │
                      ool-ir ────────────┼──► ool-activity ──┐
                                         │                   │
                      ool-maps ──────────┤                   │
                                         │                   │
                                         ├──► ool-designer ──┤
                                         │                   │
                                         │   ool-tracking ───┼──► ool-scoring
                                         │                   │
                                         │                   ├──► ool-oracle
                                         │                   │
                                         ├──► ool-social ────┤
                                         │                   │
                                         ├──► ool-feed ──────┤
                                         │    ool-forum      │
                                         │    ool-messaging  │
                                         │    ool-media      │
                                         │                   │
                                         ├──► ool-moderation │
                                         │    ool-support    │
                                         │                   │
                                         └──► ool-notification
                                              ool-analytics (Python)
                                              ool-coach (Python)
                                              ool-integration (Python)
```

**Critical path:** `ool-common` → `ool-domain` → `ool-db` → `ool-auth` → `ool-ir` → `ool-activity` → `ool-tracking` → `ool-scoring`

---

## Team Allocation Suggestion

Assuming a **4-person team**:

| Engineer | Primary Focus | Secondary Focus |
|----------|--------------|-----------------|
| **Eng 1** (Rust senior) | Shared libs, auth, IR compiler, scoring engine | Gateway, RT gateway |
| **Eng 2** (Rust mid) | Activity CRUD, tracking, maps, oracle | Social, feed |
| **Eng 3** (Full-stack) | Vue / Nuxt frontend, Activity Designer UI, tracking UI | Flutter mobile (Sprint 5+) |
| **Eng 4** (Python/ML) | Python services, analytics, DSL runtime, moderation MCP | DevOps, CI/CD, infra |

**TDD pairing suggestion:** In the early sprints (1-2), pair Eng 1 + Eng 2 for test writing sessions. One engineer writes the RED tests, the other implements GREEN. Swap roles each sprint. This builds TDD muscle and ensures consistent test quality.

---

## Risk Register

| Risk | Prob. | Impact | Mitigation | Sprint |
|------|-------|--------|------------|--------|
| IR bytecode design needs iteration | High | Medium | Tests catch regressions during redesign; property tests ensure invariants | Sprint 2 |
| Starlark integration harder than expected | Medium | Medium | Wizard + Visual first; DSL is Sprint 11; test sandbox isolation early | Sprint 11 |
| NATS JetStream throughput limits | Low | High | Benchmark early (Sprint 5); load test catches it; Kafka is fallback | Sprint 5 |
| Offline sync conflicts confuse users | Medium | Medium | LWW is simple; conflict tests ensure determinism; UI comes after feedback | Sprint 13 |
| **TDD overhead slows velocity** | Medium | Low | **Tests save time in later sprints by catching regressions. M0 investment pays off by Sprint 3.** |  All |
| Test infrastructure flaky | Medium | Medium | **Use testcontainers (not shared DB), deterministic test data, retry logic for CI** | M0 |
| Cannot hire Rust developers | Medium | High | TDD makes onboarding easier — tests document the system | Ongoing |
| TimescaleDB performance at scale | Low | Medium | Load test in Sprint 13 catches it; benchmark tests established early | Sprint 13 |
| Mobile background GPS drains battery | High | Medium | Adaptive sampling tested explicitly; test power consumption on real devices | Sprint 5 |

---

## Definition of Done (per Sprint) — TDD Edition

- [ ] All tests written in the RED phase pass (0 failures)
- [ ] No production code exists without a corresponding test
- [ ] Test coverage meets thresholds:
  - Business logic (service.rs): ≥90%
  - Repositories: ≥80%
  - Handlers: ≥80%
  - Overall per crate: ≥80%
- [ ] Property-based tests run 1000+ iterations where applicable
- [ ] `cargo clippy` and `ruff check` pass with zero warnings
- [ ] API endpoints have OpenAPI docs
- [ ] Database migrations are idempotent and tested
- [ ] CI pipeline is green (including coverage gates)
- [ ] Changes are deployed to staging
- [ ] Demo to the team at sprint review
- [ ] **Test names alone document the sprint's features** (readable without code)
