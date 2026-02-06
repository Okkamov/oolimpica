//! Oracle registration, structured message ingestion, and schema validation.
//!
//! This module provides:
//! - [`error::OracleError`] — domain-specific error types.
//! - [`validation::validate_message_against_schema`] — lightweight JSON schema checking.
//! - [`service::OracleService`] — business logic for oracle lifecycle and message submission.
//! - [`handlers`] — HTTP request/response DTOs for the Axum layer.

pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod service;
pub mod validation;

pub use pg_repository::PgOracleRepository;
