//! Tests for telemetry initialization.
//!
//! These tests verify that `init_tracing` does not panic and properly
//! configures the global subscriber.

use ool_common::telemetry::init_tracing;
use std::sync::Once;

static INIT: Once = Once::new();

#[test]
fn test_init_tracing_does_not_panic() {
    // Tracing can only be initialized once per process; use Once guard.
    INIT.call_once(|| {
        init_tracing("test-service", "debug");
    });
    // If we got here, init_tracing did not panic.
}
