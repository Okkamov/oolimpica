//! Maps module: route definitions, geofencing, and POI management.
//!
//! This crate provides:
//!
//! - [`types`] — domain types for routes, points of interest, and geofences.
//! - [`geo`] — geospatial utility functions (Haversine distance, geofence
//!   checks, closest-point-on-route projection).
//! - [`repository::MapsRepository`] — async repository trait for persistence.
//! - [`service::MapsService`] — business logic orchestration layer.
//! - [`handlers`] — DTO types for the HTTP API boundary.
//! - [`error::MapsError`] — module-level error type.

pub mod error;
pub mod geo;
pub mod handlers;
pub mod pg_repository;
pub mod repository;
pub mod service;
pub mod types;
