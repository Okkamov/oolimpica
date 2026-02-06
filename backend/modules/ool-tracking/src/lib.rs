//! Live Tracking: GPS/sensor data ingestion, normalization, and session management.
//!
//! This module provides:
//! - **Session lifecycle** — start, ingest points, complete, and query tracking sessions.
//! - **Point validation** — latitude/longitude range checks, speed/accuracy bounds,
//!   batch ordering guarantees.
//! - **Geospatial utilities** — haversine distance, total distance, and duration computation.
//! - **DTOs** — request/response types for HTTP handlers.

pub mod error;
pub mod geo;
pub mod handlers;
pub mod pg_repository;
pub mod service;
pub mod validation;

pub use pg_repository::PgTrackingRepository;
