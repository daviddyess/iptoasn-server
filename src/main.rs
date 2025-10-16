use iptoasn_server::config::Config;
use iptoasn_server::database::{AsnStore, Database, DatabaseFetcher, DatabaseUpdater};
use iptoasn_server::error::Result;
use iptoasn_server::server::create_router;
use iptoasn_server::shutdown::shutdown_signal;
use mimalloc::MiMalloc;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tracing::info;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    info!("iptoasn-server starting...");

    let config = Config::load()?;
    config.validate()?;

    info!("Configuration loaded");

    // Initial database load
    info!("Loading initial database...");
    let mut fetcher = DatabaseFetcher::new(config.database_url.clone(), &config.cache_dir)?;

    let data = match fetcher.fetch().await {
        Ok(Some(data)) => {
            info!("Downloaded new database");
            data
        }
        Ok(None) => {
            info!("Database unchanged, loading from cache");
            fetcher.load_from_cache()?
        }
        Err(e) => {
            info!("Fetch failed: {}, trying cache", e);
            fetcher.load_from_cache()?
        }
    };

    let database = Database::parse(data)?;
    let store = AsnStore::new(database);
    info!("Database ready with {} records", store.len());

    // Wrap store in Arc<RwLock> for thread-safe updates
    let store = Arc::new(RwLock::new(store));

    // Start database updater if refresh is enabled
    if config.refresh_interval > 0 {
        info!(
            "Starting database updater (interval: {} minutes)",
            config.refresh_interval
        );

        let updater_fetcher = DatabaseFetcher::new(config.database_url.clone(), &config.cache_dir)?;

        let updater = DatabaseUpdater::new(updater_fetcher, store.clone(), config.refresh_interval);

        // Spawn updater task in background
        tokio::spawn(async move {
            updater.run().await;
        });
    } else {
        info!("Database auto-update disabled");
    }

    // Create router with shared store
    let app = create_router(store);

    // Start server with graceful shutdown
    let listener = TcpListener::bind(&config.listen_addr).await?;
    info!("Server listening on {}", config.listen_addr);
    info!("Press Ctrl+C to shutdown gracefully");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("Server shutdown complete");

    Ok(())
}
