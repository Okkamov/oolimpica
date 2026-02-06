//! Authentication module: registration, login, MFA (TOTP), JWT sessions.

pub mod error;
pub mod handlers;
pub mod jwt;
pub mod repository;
pub mod service;
pub mod totp;

pub use repository::PgUserRepository;
