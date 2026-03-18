//! Scoring engine: rule evaluation, real-time scoring, leaderboard computation.
//!
//! This module provides:
//!
//! - [`engine::ScoringEngine`] — evaluates scoring parameters against event
//!   streams and produces weighted scores.
//! - [`service::ScoringService`] — orchestrates event processing, score
//!   persistence, and leaderboard retrieval.
//! - [`handlers`] — DTO types for the HTTP API layer.
//! - [`error::ScoringError`] — module-level error type.

pub mod engine;
pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod service;
