//! Oolimpica API Gateway (Control Plane)
//!
//! Handles HTTP/gRPC routing, authentication verification, and rate limiting
//! for control-plane operations (CRUD, auth, social, designer).
//!
//! The Realtime Gateway (ool-rt-gateway) handles WebSocket/QUIC connections
//! for live tracking, messaging, and presence separately.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    tracing::info!("Starting Oolimpica Gateway...");
    Ok(())
}
