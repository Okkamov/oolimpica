//! Oolimpica Core Services (Modular Monolith)
//!
//! Single binary containing all core domain modules.
//! Modules communicate via in-process function calls and internal event bus.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    tracing::info!("Starting Oolimpica Core Services...");
    Ok(())
}
