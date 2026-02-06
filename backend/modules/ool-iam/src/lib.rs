//! IAM (Identity & Access Management) — ABAC policy engine.
//!
//! Evaluates scenario-based authorization policies using attribute-based
//! access control: can(subject, action, resource, context).
//!
//! Subject attributes: system role, memberships, ownerships, account age.
//! Resource attributes: type, owner, community, visibility, state.
//! Context attributes: community policy, activity policy, time, geolocation.

pub mod error;
pub mod policy;
pub mod service;
