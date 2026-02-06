# Oolimpica — LLM Agent Work Plan (TDD)

> **Date:** 2026-02-06  
> **Purpose:** Orchestration plan for implementing Oolimpica using LLM coding agents  
> **Development discipline:** Test-Driven Development (Red-Green-Refactor)  
> **Basis:** [ARCHITECTURE.md](ARCHITECTURE.md), [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md)

---

## The Core Principle: Tests Are the Specification

In a TDD workflow for LLM agents, the traditional model of "define interfaces, then implement" evolves into something more powerful:

**The Conductor writes failing tests. Workers make them pass.**

Tests replace prose descriptions as the contract between agents. A test is unambiguous, verifiable, and executable. Unlike a trait definition (which specifies *what* to implement but not *how it should behave*), a test specifies exact expected behavior and edge cases.

```
Traditional Agent Workflow:
  Conductor → defines trait Interface    → Worker implements Interface
  Problem: Worker can implement the trait but get the behavior wrong

TDD Agent Workflow:
  Conductor → writes failing tests       → Worker makes tests pass
  Advantage: If tests pass, behavior is correct by definition
```

This is not merely a philosophical difference. It changes every wave, every dispatch, every acceptance criterion.

---

## Why TDD Is Especially Powerful for Agents

| Dimension | Without TDD | With TDD |
|-----------|-------------|----------|
| **Specification** | Prose in markdown: "ABAC should return true when Individual creates activity" | `assert!(can(&individual, Action::Create, &activity, &ctx));` — no ambiguity |
| **Verification** | Conductor reads Worker code, manually judges correctness | `cargo test`: binary pass/fail |
| **Edge cases** | "Handle error cases" (which ones?) | Explicit test per error: `test_login_when_expired_totp_then_returns_error` |
| **Regression** | Worker changes break other modules silently | Failing test catches it immediately |
| **Parallel work** | Workers may interpret specs differently | All workers implement against the same test suite — convergence guaranteed |
| **Definition of Done** | Subjective: "looks correct" | Objective: all tests green + clippy clean |

---

## The Red-Green-Refactor Cycle for Agents

### RED Phase (Conductor)

The Conductor:
1. Defines domain types (structs, enums) in `ool-domain`
2. Defines trait signatures in `ool-db`, `ool-events`
3. **Writes comprehensive test files** for each module — these tests call functions/methods that don't exist yet, assert on behaviors that aren't implemented. The test files MUST compile (use empty/stub implementations marked `todo!()` or `unimplemented!()` so the types exist) but MUST FAIL when run.
4. Commits the test files alongside stub implementations

The test file becomes the dispatch payload. No need for prose specs.

### GREEN Phase (Worker)

The Worker:
1. Reads the test file (this IS the spec)
2. Reads the domain types and trait definitions (this IS the interface)
3. Implements the minimum code to make ALL tests pass
4. Runs `cargo test -p {crate_name}` — must be all green
5. Runs `cargo clippy -p {crate_name} -- -D warnings` — must be clean

### REFACTOR Phase (Conductor)

The Conductor:
1. Reviews Worker output for cross-cutting concerns
2. Runs `cargo test --workspace` to catch integration issues
3. Refactors shared code if patterns emerge across modules
4. Adds additional tests for edge cases discovered during review
5. If new tests fail → dispatches back to Worker

```
┌─────────────────────────────────────────────────────────────┐
│                    RED-GREEN-REFACTOR                        │
│                                                             │
│   Conductor (RED)          Worker (GREEN)      Conductor    │
│   ┌──────────────┐        ┌──────────────┐    (REFACTOR)    │
│   │ Write domain │        │ Read tests   │    ┌──────────┐  │
│   │ types        │──┐     │ (= the spec) │    │ Review   │  │
│   │              │  │     │              │    │ workspace│  │
│   │ Write trait  │  │     │ Implement    │    │ test run │  │
│   │ signatures   │  ├────▶│ service.rs   │───▶│          │  │
│   │              │  │     │ repository.rs│    │ Add edge │  │
│   │ Write FAILING│  │     │ handlers.rs  │    │ case     │  │
│   │ tests        │──┘     │              │    │ tests    │  │
│   │              │        │ Run tests →  │    │          │  │
│   │ Commit stubs │        │ ALL GREEN    │    │ Commit   │  │
│   └──────────────┘        └──────────────┘    └──────────┘  │
│                                                             │
│   Tests FAIL              Tests PASS          Tests PASS    │
│   (by design)             (minimum code)      (clean code)  │
└─────────────────────────────────────────────────────────────┘
```

---

## Why Agent Plans Differ from Human Plans

| Dimension | Human Engineer | LLM Agent |
|-----------|---------------|-----------|
| **Context** | Builds mental model over weeks; carries implicit knowledge | Stateless per invocation; only knows what's in its context window |
| **Parallelism** | 1 person = 1 stream; coordination via standup/Slack | N agents = N streams; coordination via files and compilation |
| **Verification** | Code review, pair programming, intuition | **Tests pass = done. Tests fail = not done.** No gray area. |
| **Ambiguity** | Asks a colleague, makes a judgment call | Hallucinates or stalls. Tests eliminate ambiguity. |
| **Consistency** | Maintains coding style through habit | Needs explicit rules (`.cursor/rules/rust.md`) |
| **Strength** | Architecture, debugging, judgment | Implementing to spec, writing boilerplate, CRUD against test suites |
| **Weakness** | Gets bored, inconsistent on repetitive tasks | Cross-cutting integration, debugging non-obvious issues, novel design |
| **TDD fit** | Must discipline themselves to write tests first | **Tests as input is the natural agent paradigm** |

### Key Principles for Agent Orchestration (TDD Edition)

1. **Tests are the primary contract.** The Conductor writes test files that encode exact expected behaviors. These replace prose specs. Workers receive test files, not descriptions.

2. **Traits define the shape; tests define the behavior.** Traits tell the Worker *what methods to implement*. Tests tell the Worker *what those methods must do*. Both are needed. Traits alone are insufficient.

3. **One crate = one agent task.** Each Rust crate is scoped to fit within a single agent context. The dispatch includes: the crate's test files (the spec), the trait definitions (the interface), and the domain types (the vocabulary). The Worker produces: `src/` implementations that make all tests pass.

4. **`cargo test` is the integration gate.** If all crates compile and all tests pass across the workspace, the system integrates correctly. The type system prevents structural incompatibility; the tests prevent behavioral incompatibility.

5. **Vertical slices over horizontal layers.** Don't ask one agent to "write all tests" and another to "write all implementations." Each crate's tests and implementations live together. The Conductor writes the tests for a crate; one Worker implements that crate end-to-end.

6. **Triangulation prevents shortcuts.** The Conductor writes at least 2-3 test cases per behavior. A Worker can't hardcode a return value to pass one test — the second test with different input forces a real implementation.

---

## Agent Roles

### Conductor (this agent)

**Role:** Architect, test author, orchestrator, integrator.

**Responsibilities:**
- Define all shared types (`ool-domain`)
- Define all trait interfaces (`ool-db` repository traits, `ool-events` event bus trait)
- Define protobuf interfaces (`proto/*.proto`)
- **Write comprehensive failing test suites for every module** ← THIS IS THE KEY TDD CHANGE
- Write stub implementations (`todo!()`) so tests compile but fail
- Write the integration harness (monolith `main.rs` that wires modules)
- After Workers submit: run `cargo test --workspace`, dispatch fixes
- Handle cross-cutting concerns (error handling strategy, logging conventions)
- REFACTOR phase: add edge-case tests, verify cross-module contracts

**Does NOT:** Implement module business logic (that's what Workers do).

### Worker Agents (4 concurrent)

| Agent | Name | Specialization | Crates |
|-------|------|---------------|--------|
| **W1** | **Rust Core** | Rust systems programming, async, database | `ool-auth`, `ool-iam`, `ool-audit`, `ool-ir`, `ool-scoring` |
| **W2** | **Rust Features** | Rust application logic, REST APIs, CRUD | `ool-activity`, `ool-designer`, `ool-tracking`, `ool-oracle`, `ool-maps` |
| **W3** | **Frontend** | Svelte/TypeScript, UI/UX, offline | `frontend/web`, `frontend/support-ui`, Flutter foundations |
| **W4** | **Python & Infra** | Python services, DevOps, CI/CD | `services/*`, `infra/*`, `proto/*` codegen, Docker |

**Worker mindset:** "My job is to make the red tests green. The tests ARE the spec. I read them, understand what's expected, and write the minimum implementation to make them pass."

---

## Execution Waves

Work is organized into **waves**. Each wave follows the TDD cycle:
1. **Conductor (RED):** Writes failing tests + stubs for the wave's crates
2. **Workers (GREEN):** Receive crates with failing tests, implement until green
3. **Conductor (REFACTOR):** Integrates, reviews, adds edge-case tests, dispatches fixes

```
Wave 0 (Conductor: RED)
    │  Define types, traits, write failing test suites for foundation crates
    │  Commit stubs + tests (tests compile but FAIL)
    ▼
Wave 1 (W1+W2+W3+W4: GREEN)
    │  Workers implement foundation modules until all tests pass
    │  Conductor verifies workspace-wide: cargo test --workspace
    ▼
Wave 1R (Conductor: REFACTOR)
    │  Add edge-case tests, fix cross-cutting issues
    │  If new tests fail → dispatch fixes to workers
    ▼
Wave 2 (Conductor: RED)
    │  Write failing test suites for auth + activity + designer
    ▼
Wave 2 (W1+W2+W3: GREEN)
    │  Workers implement until all tests pass
    ▼
Wave 2R (Conductor: REFACTOR)
    │  ...and so on for each wave
    ▼
...
```

Full wave sequence:

```
Wave 0  (Conductor RED):   Types, traits, test suites for foundation
Wave 1  (Workers GREEN):   Foundation modules: ool-common, migrations, frontend skeleton, Docker/CI
Wave 1R (Conductor REFACTOR): Edge cases, integration verification
Wave 2  (Conductor RED):   Test suites for auth + activity + IR
Wave 2G (Workers GREEN):   ool-auth, ool-iam, ool-audit, ool-activity, ool-ir, Designer Wizard UI
Wave 2R (Conductor REFACTOR): Cross-module auth integration tests
Wave 3  (Conductor RED):   Test suites for tracking + maps + realtime
Wave 3G (Workers GREEN):   ool-rt-gateway, ool-tracking, ool-maps, Live Tracking UI, Flutter
Wave 3R (Conductor REFACTOR): End-to-end tracking flow tests
Wave 4  (Conductor RED):   Test suites for scoring + oracle
Wave 4G (Workers GREEN):   ool-scoring, ool-oracle, ool-designer backend, Activity Execution UI
Wave 4R (Conductor REFACTOR): Full activity lifecycle E2E tests
Wave 5  (Conductor RED):   Test suites for social + moderation
Wave 5G (Workers GREEN):   ool-social, ool-feed, ool-messaging, ool-moderation, Social UI
Wave 5R (Conductor REFACTOR): Social integration tests
Wave 6  (Conductor RED):   Test suites for analytics + DSL + coach
Wave 6G (Workers GREEN):   DSL compiler, analytics, coach, Visual Editor, polish
Wave 6R (Conductor REFACTOR): Final integration, load test specs
```

---

## Wave 0: Types, Traits & Failing Test Suites (Conductor Solo)

**Duration:** ~1-2 sessions  
**Goal:** Define every shared type, trait, and proto. Write failing test suites for every Wave 1 crate. The workspace compiles but `cargo test` has failures (by design).

### Task 0.1: Domain Types (`ool-domain/src/`)

Same as before: all core types (structs, enums, type aliases) that every module imports. No behavior, just the vocabulary.

```
Output files:
  backend/shared/ool-domain/src/lib.rs
  backend/shared/ool-domain/src/user.rs
  backend/shared/ool-domain/src/activity.rs
  backend/shared/ool-domain/src/community.rs
  backend/shared/ool-domain/src/group.rs
  backend/shared/ool-domain/src/oracle.rs
  backend/shared/ool-domain/src/tracking.rs
  backend/shared/ool-domain/src/scoring.rs
  backend/shared/ool-domain/src/ir.rs
  backend/shared/ool-domain/src/moderation.rs
  backend/shared/ool-domain/src/error.rs
```

### Task 0.2: Repository Traits (`ool-db/src/`)

Database abstraction layer. Trait signatures only.

### Task 0.3: Event Definitions (`ool-events/src/`)

`DomainEvent` enum, `EventBus` trait.

### Task 0.4: Protobuf Interfaces (`proto/*.proto`)

Finalize all `.proto` files.

### Task 0.5: Coding Conventions (`.cursor/rules/rust.md`) ✓ DONE

Already updated with TDD rules.

### Task 0.6: Failing Test Suites for Wave 1 Crates ← NEW (TDD)

Write test files for every crate that Wave 1 Workers will implement. The tests call functions/methods on stub types. Stubs exist (return `todo!()`) so compilation works, but tests FAIL.

#### Example: Tests for `ool-common`

```rust
// backend/shared/ool-common/tests/config_tests.rs

use ool_common::config::AppConfig;

#[test]
fn test_config_loads_from_environment_variables() {
    std::env::set_var("OOL_DATABASE_URL", "postgres://localhost/ooltest");
    std::env::set_var("OOL_REDIS_URL", "redis://localhost");
    std::env::set_var("OOL_NATS_URL", "nats://localhost");

    let config = AppConfig::from_env().expect("should load from env");

    assert_eq!(config.database_url, "postgres://localhost/ooltest");
    assert_eq!(config.redis_url, "redis://localhost");
    assert_eq!(config.nats_url, "nats://localhost");
}

#[test]
fn test_config_returns_error_when_required_var_missing() {
    std::env::remove_var("OOL_DATABASE_URL");
    let result = AppConfig::from_env();
    assert!(result.is_err());
}

#[test]
fn test_config_has_sensible_defaults_for_optional_vars() {
    std::env::set_var("OOL_DATABASE_URL", "postgres://localhost/ooltest");
    std::env::set_var("OOL_REDIS_URL", "redis://localhost");
    std::env::set_var("OOL_NATS_URL", "nats://localhost");

    let config = AppConfig::from_env().unwrap();

    assert_eq!(config.http_port, 8080);      // default
    assert_eq!(config.log_level, "info");     // default
}
```

```rust
// backend/shared/ool-common/tests/error_tests.rs

use ool_common::error::AppError;
use axum::http::StatusCode;
use axum::response::IntoResponse;

#[test]
fn test_not_found_error_returns_404() {
    let err = AppError::NotFound("user".to_string());
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn test_unauthorized_error_returns_401() {
    let err = AppError::Unauthorized;
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn test_validation_error_returns_422() {
    let err = AppError::Validation("email is required".to_string());
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[test]
fn test_internal_error_returns_500_without_leaking_details() {
    let err = AppError::Internal("database connection failed".to_string());
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    // Response body should NOT contain the internal error message
}
```

The stub in `ool-common/src/error.rs` would be:

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("validation: {0}")]
    Validation(String),
    #[error("internal: {0}")]
    Internal(String),
}

// TODO: Worker must implement IntoResponse for AppError
impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        todo!("Worker implements this")
    }
}
```

**This pattern is applied to every crate in every wave.** The Conductor writes the tests; the Worker makes them pass.

### Wave 0 Exit Criteria

- `cargo check --workspace` passes (types + traits + stubs compile)
- `cargo test --workspace` has **controlled failures**: all test files exist and compile, but tests fail on `todo!()` stubs
- The number of failing tests is tracked: this is the "test debt" each wave pays down

---

## Wave 1: Foundation (All 4 Workers — GREEN Phase)

Each Worker receives their crate with its pre-written failing test suite.

### W1 Task: Make `ool-common` Tests Pass

```
FAILING TESTS (your spec — DO NOT MODIFY these files):
  backend/shared/ool-common/tests/config_tests.rs      — 3 tests
  backend/shared/ool-common/tests/error_tests.rs        — 4 tests
  backend/shared/ool-common/tests/health_tests.rs       — 2 tests
  backend/shared/ool-common/tests/telemetry_tests.rs    — 2 tests

IMPLEMENT (replace todo!() stubs):
  backend/shared/ool-common/src/config.rs
  backend/shared/ool-common/src/error.rs
  backend/shared/ool-common/src/telemetry.rs
  backend/shared/ool-common/src/health.rs

ACCEPTANCE:
  1. cargo test -p ool-common              → ALL tests pass (11 tests, 0 failures)
  2. cargo clippy -p ool-common -- -D warnings → 0 warnings
  3. You may add ADDITIONAL tests (edge cases you discover), but NEVER modify the existing ones
```

### W2 Task: Make Database Migration Tests Pass

```
FAILING TESTS:
  backend/tests/migration_tests.rs   — tests that all migrations run against fresh PostgreSQL
  (uses testcontainers-rs to spin up a temporary PostgreSQL + PostGIS + TimescaleDB)

IMPLEMENT:
  backend/migrations/auth/001_initial.sql
  backend/migrations/iam/001_initial.sql
  backend/migrations/activity/001_initial.sql
  ... (all 17 schemas)

ACCEPTANCE:
  1. cargo test --test migration_tests      → all migrations apply cleanly
  2. Test verifies: tracking.tracking_points is a TimescaleDB hypertable
  3. Test verifies: maps.routes has a geometry column
  4. Test verifies: social.group_closure table exists
  5. Test verifies: all foreign keys and constraints are correct
```

### W3 Task: Frontend Skeleton (with test infrastructure)

```
SETUP:
  frontend/web/ — SvelteKit + TypeScript + Vitest + Playwright

TESTS TO WRITE AND MAKE PASS:
  frontend/web/src/lib/api/client.test.ts      — API client unit tests (mocked fetch)
  frontend/web/src/lib/stores/auth.test.ts     — Auth store unit tests
  frontend/web/tests/smoke.test.ts             — Playwright: app loads, navigates

ACCEPTANCE:
  1. npm run test:unit         → all Vitest unit tests pass
  2. npm run test:e2e          → Playwright smoke tests pass
  3. npm run build             → production build succeeds
  4. npm run check             → zero TypeScript errors
```

### W4 Task: Docker + CI + Proto Codegen (with test verification)

```
TESTS (verification scripts):
  scripts/test-docker-build.sh     — all 4 Docker images build successfully
  scripts/test-proto-codegen.sh    — generated Rust protobuf compiles, Python imports

IMPLEMENT:
  infra/docker/Dockerfile.monolith
  infra/docker/Dockerfile.api-gateway
  infra/docker/Dockerfile.rt-gateway
  infra/docker/Dockerfile.python
  backend/build.rs or proto crate — tonic-build
  services/shared/proto/build.py  — grpcio-tools

ACCEPTANCE:
  1. All Docker images build
  2. Generated code compiles/imports
  3. CI workflow passes
```

---

## Wave 2: Auth + Activity + Designer (W1, W2, W3 — GREEN)

### Conductor RED Phase (preceding Wave 2 GREEN):

The Conductor writes failing tests for:

#### `ool-auth` test suite (~30 tests)

```rust
// backend/modules/ool-auth/tests/registration_tests.rs

#[sqlx::test]
async fn test_register_with_valid_email_creates_user(pool: PgPool) {
    let svc = AuthService::new(pool.clone());
    let result = svc.register("alice@example.com", "StrongP@ss1").await;
    assert!(result.is_ok());
    let user = result.unwrap();
    assert_eq!(user.email, "alice@example.com");
    assert!(user.id != UserId::nil());
}

#[sqlx::test]
async fn test_register_with_duplicate_email_returns_conflict(pool: PgPool) {
    let svc = AuthService::new(pool.clone());
    svc.register("alice@example.com", "StrongP@ss1").await.unwrap();
    let result = svc.register("alice@example.com", "AnotherP@ss1").await;
    assert!(matches!(result, Err(AuthError::EmailAlreadyExists)));
}

#[sqlx::test]
async fn test_register_with_weak_password_returns_validation_error(pool: PgPool) {
    let svc = AuthService::new(pool.clone());
    let result = svc.register("alice@example.com", "123").await;
    assert!(matches!(result, Err(AuthError::WeakPassword(_))));
}

#[sqlx::test]
async fn test_password_is_stored_as_argon2id_hash(pool: PgPool) {
    let svc = AuthService::new(pool.clone());
    svc.register("alice@example.com", "StrongP@ss1").await.unwrap();
    // Directly query the credential store
    let row = sqlx::query!("SELECT password_hash FROM auth.credentials WHERE email = $1", "alice@example.com")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(row.password_hash.starts_with("$argon2id$"));
}
```

```rust
// backend/modules/ool-auth/tests/login_tests.rs

#[sqlx::test]
async fn test_login_with_correct_credentials_returns_tokens(pool: PgPool) { ... }

#[sqlx::test]
async fn test_login_with_wrong_password_returns_invalid_credentials(pool: PgPool) { ... }

#[sqlx::test]
async fn test_login_with_nonexistent_email_returns_invalid_credentials(pool: PgPool) { ... }

#[sqlx::test]
async fn test_login_with_unverified_email_returns_email_not_verified(pool: PgPool) { ... }
```

```rust
// backend/modules/ool-auth/tests/totp_tests.rs

#[sqlx::test]
async fn test_totp_enrollment_generates_secret_and_qr_uri(pool: PgPool) { ... }

#[sqlx::test]
async fn test_totp_verification_with_valid_code_succeeds(pool: PgPool) { ... }

#[sqlx::test]
async fn test_totp_verification_with_invalid_code_fails(pool: PgPool) { ... }

#[sqlx::test]
async fn test_totp_verification_with_expired_code_fails(pool: PgPool) { ... }

#[sqlx::test]
async fn test_totp_rate_limit_after_5_failed_attempts(pool: PgPool) { ... }
```

```rust
// backend/modules/ool-auth/tests/jwt_tests.rs

#[test]
fn test_jwt_contains_user_id_and_roles() { ... }

#[test]
fn test_jwt_expires_after_configured_duration() { ... }

#[test]
fn test_expired_jwt_is_rejected() { ... }

#[test]
fn test_tampered_jwt_is_rejected() { ... }

#[test]
fn test_refresh_token_rotation_invalidates_old_token() { ... }
```

```rust
// backend/modules/ool-auth/tests/api_tests.rs (HTTP level)

#[tokio::test]
async fn test_post_register_returns_201_with_user_id() { ... }

#[tokio::test]
async fn test_post_register_with_invalid_json_returns_422() { ... }

#[tokio::test]
async fn test_post_login_returns_tokens_in_response() { ... }

#[tokio::test]
async fn test_protected_endpoint_without_jwt_returns_401() { ... }

#[tokio::test]
async fn test_protected_endpoint_with_valid_jwt_returns_200() { ... }
```

#### `ool-iam` test suite (~15 tests)

```rust
// backend/modules/ool-iam/tests/abac_tests.rs

#[test]
fn test_individual_can_create_activity() { ... }

#[test]
fn test_individual_cannot_delete_other_users_activity() { ... }

#[test]
fn test_owner_can_manage_own_community() { ... }

#[test]
fn test_owner_cannot_manage_other_community() { ... }

#[test]
fn test_moderator_can_perform_delegated_actions() { ... }

#[test]
fn test_moderator_cannot_exceed_delegated_scope() { ... }

#[test]
fn test_tech_support_can_access_any_resource() { ... }

#[test]
fn test_policy_cache_returns_same_result_as_uncached() { ... }

#[test]
fn test_abac_evaluates_context_attributes() { ... }
```

#### `ool-ir` test suite (~20 tests)

```rust
// backend/modules/ool-ir/tests/bytecode_tests.rs

#[test]
fn test_push_const_and_return() { ... }

#[test]
fn test_arithmetic_addition() { ... }

#[test]
fn test_arithmetic_division_by_zero_returns_error() { ... }

#[test]
fn test_distance_divided_by_time_scoring() { ... }

#[test]
fn test_same_ir_and_events_produce_identical_score_1000_times() { ... }

#[test]
fn test_bytecode_with_too_many_instructions_is_rejected() { ... }

#[test]
fn test_stack_underflow_is_detected_at_validation() { ... }

#[test]
fn test_filter_events_by_condition() { ... }

#[test]
fn test_aggregation_sum_over_events() { ... }

#[test]
fn test_aggregation_avg_over_empty_events_returns_zero() { ... }
```

```rust
// backend/modules/ool-ir/tests/compiler_tests.rs

#[test]
fn test_wizard_answers_for_individual_bike_ride_compile_to_valid_ir() { ... }

#[test]
fn test_compiled_ir_has_correct_schema_version() { ... }

#[test]
fn test_ir_serializes_and_deserializes_identically() { ... }

#[test]
fn test_ir_validation_rejects_invalid_schema() { ... }

#[test]
fn test_ir_validation_rejects_unbounded_bytecode() { ... }
```

#### `ool-activity` test suite (~15 tests)

```rust
// backend/modules/ool-activity/tests/lifecycle_tests.rs

#[test]
fn test_new_activity_starts_as_draft() { ... }

#[test]
fn test_draft_can_be_published() { ... }

#[test]
fn test_published_can_be_activated() { ... }

#[test]
fn test_active_can_be_completed() { ... }

#[test]
fn test_completed_can_be_archived() { ... }

#[test]
fn test_draft_cannot_be_activated_directly() { ... }

#[test]
fn test_archived_cannot_be_published() { ... }

#[test]
fn test_completed_cannot_be_activated() { ... }
```

```rust
// backend/modules/ool-activity/tests/crud_tests.rs

#[sqlx::test]
async fn test_create_activity_stores_definition_and_ir(pool: PgPool) { ... }

#[sqlx::test]
async fn test_get_activity_by_id_returns_definition(pool: PgPool) { ... }

#[sqlx::test]
async fn test_list_activities_with_filter_returns_matching(pool: PgPool) { ... }

#[sqlx::test]
async fn test_preset_seeding_creates_default_activities(pool: PgPool) { ... }
```

---

### W1 GREEN: Make `ool-auth` + `ool-iam` + `ool-audit` Tests Pass

```
FAILING TESTS (your spec — DO NOT MODIFY):
  backend/modules/ool-auth/tests/registration_tests.rs   — 4 tests
  backend/modules/ool-auth/tests/login_tests.rs           — 4 tests
  backend/modules/ool-auth/tests/totp_tests.rs            — 5 tests
  backend/modules/ool-auth/tests/jwt_tests.rs             — 5 tests
  backend/modules/ool-auth/tests/api_tests.rs             — 5 tests
  backend/modules/ool-iam/tests/abac_tests.rs             — 9 tests
  backend/modules/ool-audit/tests/audit_log_tests.rs      — 5 tests

IMPLEMENT:
  ool-auth: src/service.rs, src/repository.rs, src/handlers.rs, src/jwt.rs, src/totp.rs
  ool-iam:  src/service.rs, src/policy.rs, src/repository.rs
  ool-audit: src/service.rs, src/repository.rs

RULES:
  1. NEVER modify test files
  2. Make ALL tests pass
  3. You MAY add extra tests that you write yourself
  4. cargo clippy must be clean
```

### W2 GREEN: Make `ool-activity` + `ool-ir` Tests Pass

```
FAILING TESTS (your spec — DO NOT MODIFY):
  backend/modules/ool-ir/tests/bytecode_tests.rs         — 10 tests
  backend/modules/ool-ir/tests/compiler_tests.rs          — 5 tests
  backend/modules/ool-activity/tests/lifecycle_tests.rs   — 8 tests
  backend/modules/ool-activity/tests/crud_tests.rs        — 4 tests

IMPLEMENT:
  ool-ir:       src/bytecode.rs, src/evaluator.rs, src/compiler.rs, src/validation.rs
  ool-activity: src/service.rs, src/repository.rs, src/handlers.rs, src/presets.rs

RULES:
  Same as W1.
```

### W3 GREEN: Activity Designer Wizard UI (with tests)

```
TESTS TO MAKE PASS:
  frontend/web/src/routes/designer/wizard/__tests__/wizard.test.ts  — unit tests
  frontend/web/tests/designer-wizard.test.ts                         — Playwright E2E

The Conductor provides:
  - Vitest unit tests for wizard state management (step progression, validation, persistence)
  - Playwright E2E tests for wizard flow (navigate steps, submit, verify API call)

IMPLEMENT:
  Wizard component, step components, API integration, IndexedDB persistence

RULES:
  1. All provided tests must pass
  2. npm run test:unit passes
  3. npm run test:e2e passes
```

---

## Wave 3: Tracking + Maps + Realtime (All 4 Workers — GREEN)

### Conductor RED Phase (preceding):

Tests for `ool-rt-gateway`, `ool-tracking`, `ool-maps`, Live Tracking UI, Flutter tracking.

Key test examples:

```rust
// backend/modules/ool-tracking/tests/ingestion_tests.rs

#[sqlx::test]
async fn test_tracking_point_is_stored_in_timescaledb(pool: PgPool) { ... }

#[sqlx::test]
async fn test_duplicate_point_same_session_timestamp_is_rejected(pool: PgPool) { ... }

#[sqlx::test]
async fn test_point_with_invalid_coordinates_is_rejected(pool: PgPool) { ... }

#[sqlx::test]
async fn test_batch_insert_1000_points_completes_under_1_second(pool: PgPool) { ... }
```

```rust
// backend/modules/ool-tracking/tests/file_parser_tests.rs

#[test]
fn test_parse_gpx_file_extracts_all_points() { ... }

#[test]
fn test_parse_fit_file_extracts_all_points() { ... }

#[test]
fn test_parse_tcx_file_extracts_all_points() { ... }

#[test]
fn test_parse_invalid_file_returns_error() { ... }

#[test]
fn test_parse_gpx_with_10k_points_completes_under_2_seconds() { ... }
```

```rust
// backend/modules/ool-maps/tests/route_tests.rs

#[sqlx::test]
async fn test_create_route_stores_geojson_in_postgis(pool: PgPool) { ... }

#[sqlx::test]
async fn test_route_accuracy_within_50m_returns_high_score(pool: PgPool) { ... }

#[sqlx::test]
async fn test_route_accuracy_outside_500m_returns_low_score(pool: PgPool) { ... }

#[sqlx::test]
async fn test_checkpoint_detection_within_20m(pool: PgPool) { ... }
```

```rust
// backend/modules/ool-rt-gateway/tests/websocket_tests.rs

#[tokio::test]
async fn test_websocket_upgrade_with_valid_jwt_succeeds() { ... }

#[tokio::test]
async fn test_websocket_upgrade_without_jwt_returns_401() { ... }

#[tokio::test]
async fn test_message_published_to_nats_reaches_subscribed_client() { ... }

#[tokio::test]
async fn test_rate_limiter_drops_excess_messages() { ... }

#[tokio::test]
async fn test_disconnected_client_can_reconnect_and_resume() { ... }
```

Workers W1-W4 receive their respective failing test suites and implement until green.

---

## Wave 4: Scoring + Oracle + Full Activity Flow (W1, W2, W3 — GREEN)

### Conductor RED Phase:

```rust
// backend/modules/ool-scoring/tests/scoring_tests.rs

#[tokio::test]
async fn test_individual_activity_score_updates_with_each_tracking_point() { ... }

#[tokio::test]
async fn test_group_leaderboard_sorted_by_score() { ... }

#[tokio::test]
async fn test_leaderboard_ties_broken_by_time() { ... }

#[tokio::test]
async fn test_replay_from_event_log_produces_identical_scores() { ... }

#[tokio::test]
async fn test_pillow_kicking_scoring_function_evaluates_correctly() { ... }
```

```rust
// backend/modules/ool-oracle/tests/oracle_tests.rs

#[sqlx::test]
async fn test_registered_oracle_can_submit_valid_message(pool: PgPool) { ... }

#[sqlx::test]
async fn test_unregistered_oracle_is_rejected(pool: PgPool) { ... }

#[sqlx::test]
async fn test_invalid_oracle_message_schema_is_rejected(pool: PgPool) { ... }

#[sqlx::test]
async fn test_oracle_message_routes_to_scoring_engine(pool: PgPool) { ... }
```

Workers make them green.

---

## Wave 5: Social + Moderation (All 4 Workers — GREEN)

Conductor writes test suites for:
- `ool-social`: group hierarchy, closure table, cycle detection, depth enforcement
- `ool-feed`, `ool-forum`, `ool-messaging`: CRUD + real-time delivery
- `ool-moderation`: content reporting, escalation, MCP integration
- Social UI: Playwright E2E tests

Key tests:

```rust
// backend/modules/ool-social/tests/hierarchy_tests.rs

#[sqlx::test]
async fn test_create_group_with_nested_communities(pool: PgPool) { ... }

#[sqlx::test]
async fn test_cycle_detection_prevents_circular_hierarchy(pool: PgPool) { ... }

#[sqlx::test]
async fn test_depth_exceeding_16_returns_warning(pool: PgPool) { ... }

#[sqlx::test]
async fn test_depth_exceeding_255_is_rejected(pool: PgPool) { ... }

#[sqlx::test]
async fn test_recursive_member_query_returns_all_nested_members(pool: PgPool) { ... }
```

---

## Wave 6: Analytics + DSL + Polish (All 4 Workers — GREEN)

Conductor writes test suites for:
- `ool-ir` DSL compiler path: Starlark → IR bytecode
- Analytics service: pace, speed distribution, comparison
- Coach service: rule-based recommendations
- Visual Editor API + UI E2E tests

---

## Agent Dispatch Protocol (TDD Edition)

### How the Conductor Dispatches a Task

Each task dispatched to a Worker follows this template:

```markdown
## Task: Make all tests in {crate_name} pass

### You are
A Rust backend engineer implementing the {crate_name} module for the Oolimpica platform.
Your development discipline is TDD. The tests have already been written (RED phase complete).
Your job is the GREEN phase: write the minimum code to make all tests pass.

### Context files to read FIRST
1. **Test files (YOUR SPECIFICATION — do not modify):**
   - `backend/modules/{crate_name}/tests/*_tests.rs`
   Read every test. Understand what behavior is expected. The tests ARE the spec.

2. **Interface definitions:**
   - `backend/shared/ool-domain/src/{relevant_module}.rs` — domain types
   - `backend/shared/ool-db/src/lib.rs` — repository traits to implement
   - `backend/shared/ool-events/src/lib.rs` — events to emit

3. **Stub files (your starting point):**
   - `backend/modules/{crate_name}/src/*.rs` — stubs with todo!()
   - `backend/modules/{crate_name}/Cargo.toml` — dependencies

4. **Architecture context:**
   - `docs/ARCHITECTURE.md` Section {N}
   - `.cursor/rules/rust.md` — coding conventions

### What to implement
Replace all `todo!()` stubs in `src/` with real implementations that make the tests pass.

Files to modify:
{Specific list of src/ files with one-line descriptions}

### Development process
1. Run `cargo test -p {crate_name}` — observe all failures (this is the RED state)
2. Pick the simplest failing test
3. Write the minimum code to make it pass
4. Run `cargo test -p {crate_name}` — verify it passes, others may still fail
5. Pick the next simplest failing test
6. Repeat until ALL tests pass
7. Refactor: clean up, remove duplication, improve naming — while keeping tests green
8. Run `cargo clippy -p {crate_name} -- -D warnings` — fix any warnings

### Rules
- **NEVER modify test files** (`tests/*.rs`). They are the specification.
- **NEVER modify shared crates** (`ool-domain`, `ool-db`, `ool-events`, `ool-common`).
- **NEVER add dependencies** not already in the workspace `Cargo.toml`.
- You MAY add additional tests in new files (e.g., `tests/extra_edge_cases.rs`) for cases you discover.
- If you need a type or trait that doesn't exist in shared crates, leave a `TODO` comment.
- Follow `.cursor/rules/rust.md` strictly.

### Acceptance criteria
- `cargo test -p {crate_name}` → ALL tests pass, 0 failures
- `cargo clippy -p {crate_name} -- -D warnings` → 0 warnings
- No `todo!()` or `unimplemented!()` remaining in `src/`
- All public functions have doc comments
```

### How the Conductor Integrates Results (REFACTOR Phase)

After each wave's GREEN phase completes:

```
1. Collect all modified files from all Workers.

2. Run: cargo test --workspace
   - If failures: identify the failing crate and test.
     - If the failure is in a Worker's crate: dispatch fix back to that Worker.
     - If the failure is a cross-module integration issue: Conductor fixes it.

3. Run: cargo clippy --workspace -- -D warnings
   - Dispatch fixes as needed.

4. If frontend was modified: npm run test:unit && npm run test:e2e && npm run build

5. Conductor REFACTOR actions:
   a. Add edge-case tests discovered during review (new RED tests)
   b. If any new tests fail → dispatch to the owning Worker
   c. Add cross-module contract tests:
      - "Auth issues JWT → Activity endpoint accepts it"
      - "Tracking emits event → Scoring receives and processes it"
      - "Oracle message arrives → Scoring recomputes"
   d. Verify audit log entries exist for all privileged actions
   e. Verify ABAC checks are present on all protected endpoints

6. Run: cargo tarpaulin --workspace -- report coverage
   - Flag any module below 80% coverage
   - Dispatch coverage improvement tasks if needed

7. Commit the wave with message: "Wave N: [description] (all tests green)"
```

---

## Test Infrastructure Requirements

### Rust Testing Stack

| Tool | Purpose |
|------|---------|
| `#[test]` + `#[tokio::test]` | Unit and async unit tests |
| `#[sqlx::test]` | Database integration tests (auto-rollback transactions) |
| `testcontainers-rs` | Spin up PostgreSQL+PostGIS+TimescaleDB, Redis, NATS for integration tests |
| `axum::test` / `tower::ServiceExt` | HTTP API testing without network |
| `wiremock` | Mock external HTTP services |
| `cargo-tarpaulin` | Code coverage measurement |
| `proptest` or `quickcheck` | Property-based testing for IR bytecode, scoring determinism |
| `criterion` | Performance benchmarks (not TDD per se, but validates SLA tests) |

### Frontend Testing Stack

| Tool | Purpose |
|------|---------|
| Vitest | Unit tests for stores, utilities, API client |
| Svelte Testing Library | Component unit tests |
| Playwright | E2E tests (wizard flow, tracking view, auth flow) |
| MSW (Mock Service Worker) | Mock API for frontend tests |

### Python Testing Stack

| Tool | Purpose |
|------|---------|
| pytest | All Python tests |
| pytest-asyncio | Async service tests |
| httpx / TestClient | FastAPI endpoint tests |
| factory_boy | Test data factories |
| coverage.py | Code coverage |

---

## Estimated Agent Sessions (TDD Edition)

| Phase | Wave | Workers | Sessions per Worker | Total Sessions | Notes |
|-------|------|---------|--------------------|--------------------|-------|
| RED | 0 | 1 (Conductor) | 2 large | 2 | Types + traits + ALL failing test suites |
| GREEN | 1 | 4 | 1 each | 4 | Foundation implementations |
| REFACTOR | 1R | 1 (Conductor) | 1 | 1 | Edge cases, integration |
| RED | 2-pre | 1 (Conductor) | 1 | 1 | Test suites for auth + activity |
| GREEN | 2 | 3 | 1–2 each | 5 | Auth, Activity, Designer UI |
| REFACTOR | 2R | 1 (Conductor) | 1 | 1 | Cross-module auth contracts |
| RED | 3-pre | 1 (Conductor) | 1 | 1 | Test suites for tracking + maps |
| GREEN | 3 | 4 | 1–2 each | 6 | RT Gateway, Tracking, Maps, Flutter |
| REFACTOR | 3R | 1 (Conductor) | 1 | 1 | E2E tracking flow |
| RED | 4-pre | 1 (Conductor) | 1 | 1 | Test suites for scoring + oracle |
| GREEN | 4 | 3 | 1 each | 3 | Scoring, Oracle, Activity Execution UI |
| REFACTOR | 4R | 1 (Conductor) | 1 | 1 | Full lifecycle E2E |
| RED | 5-pre | 1 (Conductor) | 1 | 1 | Test suites for social |
| GREEN | 5 | 4 | 2 each | 8 | Social, Feed, Messaging, Moderation |
| REFACTOR | 5R | 1 (Conductor) | 1 | 1 | Social integration |
| RED | 6-pre | 1 (Conductor) | 1 | 1 | Test suites for analytics + DSL |
| GREEN | 6 | 4 | 2 each | 8 | DSL, Analytics, Coach, Visual Editor |
| REFACTOR | 6R | 1 (Conductor) | 1 | 1 | Final integration |
| Fix-up | — | 1 (Conductor) | 3–5 | 4 | Cross-wave regressions |
| **Total** | | | | **~51 sessions** | **~10-14 hours wall time** |

The TDD approach adds ~30% more Conductor sessions (writing test suites) but **reduces Worker rework** because specs are unambiguous. Net effect: slightly more total sessions, significantly fewer fix-up iterations.

---

## What the Agents Cannot Do (Human Required)

| Task | Why |
|------|-----|
| **UX design decisions** | "Should the wizard have 10 steps or 7?" requires user empathy |
| **Writing the right tests** | Conductor writes tests, but edge cases from real-world usage require human insight |
| **Production debugging** | Agents can't reproduce "it works locally but not in staging" |
| **Performance tuning** | Profiling requires observing real behavior under real load |
| **Security review** | Agents can implement known patterns but can't think adversarially |
| **Infrastructure provisioning** | Real cloud accounts, DNS, TLS certs need human access |
| **Third-party API integration** | Strava OAuth flow needs real credentials and testing |
| **Mobile app store deployment** | Signing keys, store listings, review process |
| **Conflict resolution in sync** | The sync protocol edge cases need real-world testing |
| **Exploratory testing** | Humans find bugs that no one thought to write a test for |

The optimal workflow: **humans write the hardest tests (edge cases, security), Conductor writes the specification tests, Workers make them pass. Humans then do exploratory testing on the result.**

---

## Quick Start: Running Wave 0 Right Now

The Conductor (this agent) can begin Wave 0 immediately. The TDD-first approach means Wave 0 is larger than before — it includes not just types and traits, but comprehensive failing test suites.

Priority order:
1. `ool-domain/src/` — all domain types
2. `ool-common/src/` — stubs (config, errors, telemetry)
3. `ool-events/src/` — event enum, event bus trait
4. `ool-db/src/` — repository traits
5. **Test suites for Wave 1 crates** — failing tests for `ool-common`, migrations, frontend
6. `.cursor/rules/rust.md` — coding conventions (✓ already done)

Once these are committed, Workers can be dispatched for Wave 1 with a clear, testable mandate.
