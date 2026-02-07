//! Oolimpica Core Services — Modular Monolith
//!
//! Single binary containing all core domain modules.
//! Modules communicate via in-process function calls and internal event bus.
//!
//! # Architecture
//!
//! Routes are grouped by module under `/api/v1/{module}/...`.
//! Each module provides its own handler DTOs; actual business logic
//! is wired through services that take repository trait implementations.
//!
//! Phase 1: In-memory event bus, direct DB queries.
//! Phase 2+: NATS JetStream event bus, potential service extraction.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use ool_auth::jwt::JwtConfig;
use ool_common::config::AppConfig;
use ool_db::DbPool;

mod extractors;
mod routes;
mod state;

use state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if present.
    AppConfig::load_dotenv();

    // Initialize telemetry.
    ool_common::telemetry::init_tracing("oolimpica", "info");

    // Load configuration.
    let config = AppConfig::from_env()?;
    tracing::info!(db = %config.database_url, "connecting to database");

    // Create database connection pool.
    let pool = DbPool::connect(&config.database_url).await?;
    tracing::info!("database pool created");

    // Configure JWT.
    let jwt_config = JwtConfig {
        secret: if config.jwt_secret.is_empty() {
            tracing::warn!("OOL_JWT_SECRET not set, using default dev secret");
            "default-dev-secret-change-in-production".to_string()
        } else {
            config.jwt_secret.clone()
        },
        ..JwtConfig::default()
    };

    // Build application state with all services.
    let shared_state = Arc::new(AppState::new(pool, jwt_config));
    tracing::info!("application state initialized with all services");

    // Build the application router.
    let app = Router::new()
        // Health check (stateless).
        .route("/healthz", get(ool_common::health::health_handler))
        // API v1 routes grouped by module.
        .nest("/api/v1", routes::api_v1_router())
        // Middleware.
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        // Inject shared state.
        .with_state(shared_state);

    // Determine listen address.
    let addr = SocketAddr::from(([0, 0, 0, 0], config.http_port));
    tracing::info!(%addr, "starting Oolimpica Core Services");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
