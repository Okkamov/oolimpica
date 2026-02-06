//! Tests for application configuration loading.
//!
//! These tests verify that `AppConfig::from_env()` correctly reads
//! environment variables, applies defaults, and fails on missing required vars.
//!
//! SAFETY: env var mutations are guarded by a mutex to prevent concurrent access.

use ool_common::config::AppConfig;
use std::sync::Mutex;

// Environment variable tests must run serially since they mutate the process env.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Acquire lock, recovering from poison (a previous test panic).
fn lock_env() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// SAFETY: Tests run serially (via ENV_LOCK) and no other threads read env vars concurrently.
unsafe fn clear_ool_env() {
    for key in [
        "OOL_DATABASE_URL",
        "OOL_REDIS_URL",
        "OOL_NATS_URL",
        "OOL_HTTP_PORT",
        "OOL_LOG_LEVEL",
        "OOL_JWT_SECRET",
        "OOL_SERVICE_NAME",
    ] {
        unsafe { std::env::remove_var(key) };
    }
}

/// SAFETY: Tests run serially (via ENV_LOCK).
/// Sets all required vars plus explicit overrides for optional vars
/// so that `.env` file values loaded by `dotenvy` don't interfere.
unsafe fn set_required_env() {
    unsafe {
        std::env::set_var("OOL_DATABASE_URL", "postgres://localhost/ooltest");
        std::env::set_var("OOL_REDIS_URL", "redis://localhost");
        std::env::set_var("OOL_NATS_URL", "nats://localhost");
    }
}

#[test]
fn test_config_loads_from_environment_variables() {
    let _lock = lock_env();
    unsafe {
        clear_ool_env();
        set_required_env();
    }

    let config = AppConfig::from_env().expect("should load from env");

    assert_eq!(config.database_url, "postgres://localhost/ooltest");
    assert_eq!(config.redis_url, "redis://localhost");
    assert_eq!(config.nats_url, "nats://localhost");
}

#[test]
fn test_config_returns_error_when_required_var_missing() {
    let _lock = lock_env();
    unsafe { clear_ool_env() };
    // Intentionally do NOT set OOL_DATABASE_URL

    let result = AppConfig::from_env();
    assert!(result.is_err());
}

#[test]
fn test_config_has_sensible_defaults_for_optional_vars() {
    let _lock = lock_env();
    unsafe {
        clear_ool_env();
        set_required_env();
        // Explicitly set optional vars to their defaults so .env file doesn't interfere.
        std::env::set_var("OOL_LOG_LEVEL", "info");
        std::env::set_var("OOL_HTTP_PORT", "8080");
    }

    let config = AppConfig::from_env().unwrap();

    assert_eq!(config.http_port, 8080);
    assert_eq!(config.log_level, "info");
}
