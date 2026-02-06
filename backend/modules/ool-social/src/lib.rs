//! Social module — community/group management, hierarchy enforcement, and membership.
//!
//! This crate provides:
//! - [`CommunityService`] for creating communities and managing members.
//! - [`GroupService`] for hierarchical group management with cycle detection
//!   and depth enforcement.
//! - [`SocialError`] covering all failure modes.
//! - HTTP handler DTOs for REST endpoints.

pub mod community_service;
pub mod error;
pub mod group_service;
pub mod handlers;
pub mod pg_repository;

pub use community_service::CommunityService;
pub use error::SocialError;
pub use group_service::GroupService;
