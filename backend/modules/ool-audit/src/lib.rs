//! Audit/Event Log — append-only log for privileged actions.
//!
//! Records all security events, moderation decisions, and privileged
//! actions for compliance and traceability. Tamper-evident storage
//! in PostgreSQL with NATS JetStream for real-time streaming.

pub mod error;
pub mod service;
