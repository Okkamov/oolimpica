//! Telemetry initialization (structured logging via `tracing`).

use tracing_subscriber::{fmt, EnvFilter};

/// Initialize the global tracing subscriber with structured JSON logging.
///
/// Uses the `OOL_LOG_LEVEL` environment variable (or `default_level`) to
/// configure the filter. In production, output is JSON; in development,
/// output is human-readable.
pub fn init_tracing(service_name: &str, default_level: &str) {
    let env_filter = EnvFilter::try_from_env("OOL_LOG_LEVEL")
        .unwrap_or_else(|_| EnvFilter::new(default_level));

    let is_production = std::env::var("OOL_ENV")
        .map(|v| v == "production")
        .unwrap_or(false);

    if is_production {
        fmt()
            .json()
            .with_env_filter(env_filter)
            .with_target(true)
            .with_thread_ids(true)
            .with_file(false)
            .with_line_number(false)
            .init();
    } else {
        fmt()
            .with_env_filter(env_filter)
            .with_target(true)
            .with_thread_ids(false)
            .init();
    }

    tracing::info!(service = service_name, "tracing initialized");
}
