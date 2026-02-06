//! Moderation core — policy enforcement, content report handling.
//!
//! Implements the Rust-side moderation logic: policy evaluation,
//! content report workflow, escalation (L1 → L2 → L3).
//! MCP-based AI moderation is in the Python sidecar (`ool-moderation-mcp`).

pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod repository;
pub mod service;
pub mod types;
