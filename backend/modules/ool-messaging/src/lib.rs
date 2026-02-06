//! Real-time messaging: 1:1 DMs, group chat, and in-activity chat.
//!
//! This module provides:
//!
//! - [`types`] — strongly-typed identifiers (`ConversationId`, `MessageId`),
//!   conversation kinds, and message structures.
//! - [`repository::MessagingRepository`] — persistence trait for conversations
//!   and messages.
//! - [`service::MessagingService`] — business logic: participant validation,
//!   message length enforcement, conversation creation.
//! - [`handlers`] — DTO types for the HTTP API layer.
//! - [`error::MessagingError`] — module-level error type.

pub mod error;
pub mod handlers;
pub mod pg_repository;
pub mod repository;
pub mod service;
pub mod types;
