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

use axum::{routing::get, Router};
use std::net::SocketAddr;

mod routes;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if present.
    ool_common::config::AppConfig::load_dotenv();

    // Initialize telemetry.
    ool_common::telemetry::init_tracing("oolimpica", "info");

    // Build the application router.
    let app = Router::new()
        // Health check
        .route("/healthz", get(ool_common::health::health_handler))
        // API v1 routes grouped by module
        .nest("/api/v1", routes::api_v1_router());

    // Determine listen address.
    let port: u16 = std::env::var("OOL_HTTP_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!(%addr, "starting Oolimpica Core Services");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
