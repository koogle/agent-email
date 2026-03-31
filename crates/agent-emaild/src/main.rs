mod api;
mod config;
mod store;

use std::sync::Arc;

use clap::Parser;
use tokio::net::UnixListener;
use tracing::info;

use crate::config::load_config;
use crate::store::Store;

#[derive(Parser)]
#[command(name = "agent-emaild", about = "Agent email/IRC daemon")]
struct Args {
    /// Path to config file
    #[arg(short, long, default_value = "config.toml")]
    config: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agent_emaild=info".into()),
        )
        .init();

    let args = Args::parse();
    let config = load_config(&args.config)?;
    let socket_path = config.socket_path();

    info!("Starting agent-emaild");
    info!("Socket: {}", socket_path);

    // Ensure parent directory exists
    if let Some(parent) = std::path::Path::new(&socket_path).parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Remove stale socket file if it exists
    let _ = std::fs::remove_file(&socket_path);

    let store = Arc::new(Store::new());
    let app = api::router(store.clone());

    let listener = UnixListener::bind(&socket_path)?;
    info!("Listening on {}", socket_path);

    // TODO: Spawn IMAP watcher task when email config is present
    // TODO: Spawn IRC client tasks for each configured server

    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    // Clean up socket on shutdown
    let _ = std::fs::remove_file(&socket_path);
    info!("Shutdown complete");

    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to listen for ctrl+c");
    info!("Shutdown signal received");
}
