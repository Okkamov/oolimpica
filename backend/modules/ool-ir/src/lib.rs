//! Activity IR (Intermediate Representation) — the deterministic compilation target.
//!
//! All designer interfaces (Visual Editor, Wizard, Starlark DSL) compile
//! to Activity IR. The runtime (scoring, state machine, route evaluation)
//! executes only the IR, never UI objects.
//!
//! Key properties:
//! - Deterministic: same IR + same events = same scores
//! - Serializable: stored as versioned binary; portable across server and client
//! - Sandboxed: scoring bytecode executes with CPU/memory/time limits
//! - Versionable: immutable once published; modifications create new versions

pub mod bytecode;
pub mod compiler;
pub mod error;
pub mod evaluator;
pub mod validation;
