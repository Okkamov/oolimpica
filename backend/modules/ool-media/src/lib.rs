//! Media upload, processing pipeline, CDN integration.
//!
//! This module provides:
//! - **Upload initiation** — validate MIME types and file sizes, generate storage keys.
//! - **Processing lifecycle** — track assets through Pending → Processing → Completed / Failed.
//! - **CDN URL generation** — associate completed assets with their public CDN URLs.
//! - **DTOs** — request/response types for HTTP handlers.

pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod repository;
pub mod service;
pub mod types;
