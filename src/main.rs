mod config;
mod db;
mod error;
mod events_reader;
mod metadata_reader;
mod models;
mod token_indexer;

use config::Config;
use error::Result;
use token_indexer::NftIndexer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let config = Config::load()?;

    init_logging(&config.logging.level, &config.logging.format)?;

    tracing::info!("NFT Indexer starting...");
    tracing::info!(
        "Network: {} (chain_id: {})",
        config.network.rpc_url,
        config.network.chain_id
    );
    tracing::info!("MongoDB: {}", config.mongodb.uri);
    tracing::info!("Starting from block: {}", config.network.start_block);

    NftIndexer::run(config).await?;

    Ok(())
}

fn init_logging(level: &str, format: &str) -> Result<()> {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level));

    match format {
        "json" => {
            tracing_subscriber::registry()
                .with(env_filter)
                .with(tracing_subscriber::fmt::layer().json())
                .init();
        }
        _ => {
            tracing_subscriber::registry()
                .with(env_filter)
                .with(tracing_subscriber::fmt::layer().pretty())
                .init();
        }
    }

    Ok(())
}
