//! Application configuration loaded from environment variables.

use serde::Deserialize;

/// Top-level application configuration.
///
/// Required environment variables: `OOL_DATABASE_URL`, `OOL_REDIS_URL`, `OOL_NATS_URL`.
/// Optional variables have sensible defaults.
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    /// PostgreSQL connection string.
    pub database_url: String,
    /// Redis connection string.
    pub redis_url: String,
    /// NATS connection string.
    pub nats_url: String,
    /// HTTP listen port (default: 8080).
    #[serde(default = "default_http_port")]
    pub http_port: u16,
    /// Log level (default: "info").
    #[serde(default = "default_log_level")]
    pub log_level: String,
    /// JWT signing secret (Ed25519 seed, base64).
    #[serde(default)]
    pub jwt_secret: String,
    /// Service name for telemetry.
    #[serde(default = "default_service_name")]
    pub service_name: String,
}

fn default_http_port() -> u16 {
    8080
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_service_name() -> String {
    "oolimpica".to_string()
}

impl AppConfig {
    /// Load `.env` file if present (no-op in production when absent).
    ///
    /// Call this once, early in `main()`, before [`AppConfig::from_env()`].
    pub fn load_dotenv() {
        let _ = dotenvy::dotenv();
    }

    /// Load configuration from environment variables prefixed with `OOL_`.
    ///
    /// Call [`AppConfig::load_dotenv()`] before this if you want `.env` file support.
    ///
    /// # Errors
    ///
    /// Returns an error if required environment variables are missing.
    pub fn from_env() -> Result<Self, AppConfigError> {
        let database_url = std::env::var("OOL_DATABASE_URL")
            .map_err(|_| AppConfigError::MissingVar("OOL_DATABASE_URL".into()))?;
        let redis_url = std::env::var("OOL_REDIS_URL")
            .map_err(|_| AppConfigError::MissingVar("OOL_REDIS_URL".into()))?;
        let nats_url = std::env::var("OOL_NATS_URL")
            .map_err(|_| AppConfigError::MissingVar("OOL_NATS_URL".into()))?;

        let http_port = std::env::var("OOL_HTTP_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(default_http_port);

        let log_level = std::env::var("OOL_LOG_LEVEL").unwrap_or_else(|_| default_log_level());
        let jwt_secret = std::env::var("OOL_JWT_SECRET").unwrap_or_default();
        let service_name =
            std::env::var("OOL_SERVICE_NAME").unwrap_or_else(|_| default_service_name());

        Ok(Self {
            database_url,
            redis_url,
            nats_url,
            http_port,
            log_level,
            jwt_secret,
            service_name,
        })
    }
}

/// Errors that can occur during configuration loading.
#[derive(Debug, thiserror::Error)]
pub enum AppConfigError {
    #[error("missing required environment variable: {0}")]
    MissingVar(String),

    #[error("invalid configuration value: {0}")]
    InvalidValue(String),
}
