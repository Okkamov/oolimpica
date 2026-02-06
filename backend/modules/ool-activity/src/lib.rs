//! Activity Definition CRUD, lifecycle state machine, versioning, and participant management.
//!
//! This module owns the full activity lifecycle:
//!
//! - **Definitions** — create, publish, deprecate activity templates.
//! - **Instances** — instantiate published definitions and drive them through
//!   the `ActivityState` state machine (Draft → Published → Active → … → Archived).
//! - **DTOs** — request/response types for HTTP handlers.

pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod service;

pub use error::ActivityError;
pub use service::ActivityService;
