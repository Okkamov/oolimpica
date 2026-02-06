//! Support ticket management, escalation, and agent assignment.
//!
//! This module provides:
//! - Ticket and message types with strongly-typed IDs
//! - A repository trait for persistence
//! - A service implementing the full ticket lifecycle
//! - HTTP DTOs for the support API

pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod repository;
pub mod service;
pub mod types;
