//! Threaded discussions and per-community/group forums.
//!
//! This module provides:
//!
//! - **Types** — [`ThreadId`], [`PostId`], [`ForumThread`], [`Post`], and
//!   associated creation structs.
//! - **Repository trait** — [`ForumRepository`] defines the persistence
//!   interface for forum data.
//! - **Service** — [`ForumService`] orchestrates repository calls and
//!   enforces business rules (e.g. locked-thread checks).
//! - **DTOs** — Request/response types for the HTTP API layer.
//! - **Errors** — [`ForumError`] covers all forum-specific failure modes.

pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod repository;
pub mod service;
pub mod types;

// Re-export the most commonly used items at crate root.
pub use error::ForumError;
pub use repository::ForumRepository;
pub use service::ForumService;
pub use types::{ForumThread, NewPost, NewThread, Post, PostId, ThreadId};
