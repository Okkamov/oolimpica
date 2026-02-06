//! Oolimpica Realtime Gateway
//!
//! Dedicated gateway for long-lived WebSocket connections (QUIC in future).
//! Handles live tracking data ingestion, real-time messaging, and presence.
//! Applies per-device/per-activity rate limits and backpressure.
//! Connections are sharded by activity_id to isolate hot activities.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    tracing::info!("Starting Oolimpica Realtime Gateway...");
    Ok(())
}
