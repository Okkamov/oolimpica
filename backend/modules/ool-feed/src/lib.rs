//! Activity feed generation, fan-out-on-read, and aggregation.
//!
//! This module provides:
//! - **Feed types** — [`FeedItem`], [`FeedEventType`], cursor-based pagination primitives.
//! - **Repository trait** — [`FeedRepository`] for pluggable persistence backends.
//! - **Feed service** — [`FeedService`] for recording events and serving paginated feeds.
//! - **DTOs** — request/response types for HTTP handlers.
//!
//! # Design
//!
//! Phase 1 uses a **fan-out-on-read** approach: events are written once and
//! the feed is assembled at query time by filtering relevant items for the
//! requesting user.

pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod repository;
pub mod service;
pub mod types;
