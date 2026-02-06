//! Core domain types for the Oolimpica platform.
//!
//! This crate defines the shared vocabulary used across all modules:
//! users, activities, communities, groups, oracles, tracking, scoring,
//! the Activity IR, and moderation types.
//!
//! # Design Principles
//!
//! - **No behavior, just data.** This crate defines structs, enums, and type aliases.
//!   Business logic lives in the owning module crates.
//! - **Newtype IDs.** Every entity has a strongly-typed ID wrapper (e.g., `UserId`, `ActivityId`).
//! - **Serde-enabled.** All types derive `Serialize`/`Deserialize` for JSON and protobuf interop.
//! - **UUIDv7 keys.** All entity IDs use time-ordered UUIDv7 for index performance.

pub mod activity;
pub mod community;
pub mod error;
pub mod group;
pub mod ir;
pub mod moderation;
pub mod oracle;
pub mod scoring;
pub mod tracking;
pub mod user;

// Re-export commonly used types at crate root for ergonomic imports.
pub use activity::*;
pub use community::*;
pub use error::DomainError;
pub use group::*;
pub use ir::*;
pub use moderation::*;
pub use oracle::*;
pub use scoring::*;
pub use tracking::*;
pub use user::*;
