# Rust Coding Conventions — Oolimpica

These conventions apply to all Rust code in the `backend/` workspace. Every agent and engineer must follow them.

## TDD is the Development Discipline

**Test-Driven Development is not optional. It is the way this project is built.**

Every feature, every module, every function follows the **Red-Green-Refactor** cycle:

1. **RED:** Write a test that describes the desired behavior. Run it. It MUST fail. If it passes, the test is wrong.
2. **GREEN:** Write the minimum code to make the test pass. No more. Resist the urge to add "obvious" extras.
3. **REFACTOR:** Clean up the code while keeping all tests green. Extract common logic, improve naming, remove duplication.

### TDD Rules

- **No production code without a failing test.** If you're about to write a function, ask: "What test would call this?" Write that test first.
- **One behavior per test.** A test named `test_registration` is too broad. `test_registration_with_valid_email_creates_user` and `test_registration_with_duplicate_email_returns_conflict` are correct.
- **Tests are documentation.** A reader should understand what the module does by reading only the test names. Use descriptive names: `test_{action}_when_{condition}_then_{expected_outcome}`.
- **Tests are the spec.** In the agent workflow, the Conductor writes failing tests. Workers make them pass. The tests ARE the specification.
- **Triangulation.** Don't generalize from one test case. Add a second case that forces the general solution. Example: don't just test scoring with one participant — test with one, then add a test with many, then add edge cases (zero, ties).
- **Test at the right level:**
  - **Unit tests** for pure business logic (scoring bytecode, IR validation, ABAC policy evaluation, state machine transitions)
  - **Integration tests** for database interactions (repositories against real PostgreSQL via `#[sqlx::test]`)
  - **API tests** for HTTP endpoints (using `axum::test` helpers with in-memory state or test DB)
  - **Contract tests** for cross-module boundaries (test that events emitted by module A are correctly consumed by module B)

### Test File Structure

```
ool-{name}/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── service.rs         ← business logic
│   ├── service_tests.rs   ← unit tests (in same dir, #[cfg(test)] mod tests)
│   ├── repository.rs      ← database implementation
│   ├── handlers.rs        ← HTTP handlers
│   └── models.rs
├── tests/                  ← integration tests
│   ├── api_tests.rs       ← HTTP API tests (full request/response cycle)
│   ├── repository_tests.rs← database integration tests (#[sqlx::test])
│   └── contract_tests.rs  ← cross-module contract tests
```

### Test Naming Convention

```rust
#[test]
fn test_create_activity_when_valid_definition_then_returns_draft() { ... }

#[test]
fn test_create_activity_when_duplicate_name_then_returns_conflict() { ... }

#[test]
fn test_publish_activity_when_draft_then_state_changes_to_published() { ... }

#[test]
fn test_publish_activity_when_already_active_then_returns_invalid_transition() { ... }
```

### Test Utilities

Each module should have a `testutil` module (behind `#[cfg(test)]`) with factory functions:

```rust
#[cfg(test)]
pub mod testutil {
    use super::*;

    pub fn a_valid_user() -> NewUser {
        NewUser {
            email: format!("test-{}@example.com", Uuid::new_v4()),
            password: "SecureP@ss1".to_string(),
        }
    }

    pub fn a_valid_activity() -> NewActivityDefinition {
        NewActivityDefinition {
            name: "Test Activity".to_string(),
            sport_id: SportId::new_v4(),
            activity_type: ActivityType::Individual,
            // ... sensible defaults for every field
        }
    }
}
```

### Coverage Requirements

- **Business logic (service.rs):** 90%+ line coverage
- **Repository implementations:** 80%+ (tested via `#[sqlx::test]`)
- **HTTP handlers:** 80%+ (tested via API tests)
- **Domain types (ool-domain):** 100% for any method/impl, N/A for pure data structs
- **Overall per crate:** Must not drop below 80%

Measure with `cargo tarpaulin -p {crate_name}`.

### What Gets Tested vs. What Doesn't

| Test | Don't Test |
|------|-----------|
| Business rules and logic | Framework boilerplate (axum routing setup) |
| State transitions | Serde derives (unless custom impl) |
| Error conditions and edge cases | Third-party library internals |
| Repository queries (against real DB) | Generated protobuf code |
| API request/response contracts | Logging output |
| Event emission | Configuration loading (test at integration level) |
| ABAC policy evaluation | |

---

## Error Handling

- Library crates (`ool-*`): define a crate-specific error enum using `thiserror`.
  ```rust
  #[derive(Debug, thiserror::Error)]
  pub enum AuthError {
      #[error("invalid credentials")]
      InvalidCredentials,
      #[error("totp verification failed")]
      TotpFailed,
      #[error("database error: {0}")]
      Database(#[from] sqlx::Error),
  }
  ```
- Binary crates (gateway, monolith): use `anyhow::Result` in `main()` and top-level wiring only.
- Repository implementations: return `Result<T, DbError>` where `DbError` is from `ool-db`.
- axum handlers: return `Result<Json<T>, AppError>` where `AppError` is from `ool-common` and implements `IntoResponse`.

## Logging

- Use `tracing`, not `log` or `println!`.
- Always use structured fields:
  ```rust
  tracing::info!(user_id = %id, email = %email, "user registered");
  ```
- Log levels: `error` for failures, `warn` for degraded, `info` for business events, `debug` for detailed flow, `trace` for data dumps.

## Naming

- Modules: `snake_case` (`user_repository`, `tracking_point`)
- Types: `PascalCase` (`ActivityDefinition`, `TrackingPoint`)
- Functions: `snake_case` (`create_activity`, `find_by_id`)
- Constants: `SCREAMING_SNAKE_CASE`
- REST endpoints: `kebab-case` (`/api/v1/activity-definitions`)
- Database tables: `snake_case` (`activity_definitions`, `tracking_points`)
- Database schemas: one per module (`auth`, `activity`, `tracking`, etc.)

## SQL

- All queries use `sqlx::query!` or `sqlx::query_as!` for compile-time checking where possible.
- Fallback to `sqlx::query` (unchecked) only for dynamic queries (filters, pagination).
- All tables have `created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`.
- All mutations have `updated_at TIMESTAMPTZ` where appropriate.
- Use UUIDv7 for primary keys (time-ordered for index performance).

## Module Structure

Each module crate follows this layout:
```
ool-{name}/
├── Cargo.toml
├── src/
│   ├── lib.rs          — public API (re-exports)
│   ├── service.rs      — business logic (the core)
│   ├── repository.rs   — database implementation of the repo trait
│   ├── handlers.rs     — axum HTTP handlers (if the module exposes REST)
│   ├── events.rs       — event emission/handling
│   └── models.rs       — module-internal types (not in ool-domain)
├── tests/              — integration tests (TDD: written FIRST)
│   ├── api_tests.rs
│   └── repository_tests.rs
```

## Dependencies

- Do not add dependencies not already in the workspace `Cargo.toml`.
- If you need a new dependency, add a `TODO` comment and notify the Conductor.
- Use workspace dependencies (`dep.workspace = true`), never pin versions in module Cargo.toml.

## What Not to Do

- Do not use `unwrap()` or `expect()` in library code. Use `?` operator.
- Do not use `unsafe` unless absolutely necessary and documented.
- Do not access another module's database tables directly. Use published views or domain events.
- Do not put business logic in handlers. Handlers parse input, call service, format output.
- Do not use `String` where a newtype (`UserId`, `ActivityId`) is defined in `ool-domain`.
- **Do not write production code without a failing test first.**
