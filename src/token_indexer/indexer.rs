use crate::config::Config;
use crate::db::{CollectionsRepository, DatabaseClient, StateRepository, TokensRepository};
use crate::error::{IndexerError, Result};
use crate::events_reader::EventsReader;
use crate::metadata_reader::MetadataFetcher;
use crate::token_indexer::processor::EventProcessor;
use crate::token_indexer::state::IndexerState;
use ethers::prelude::*;
use std::sync::Arc;
use std::time::Duration;

pub struct NftIndexer {
    events_reader: Arc<EventsReader>,
    processor: EventProcessor,
    state: IndexerState,
    config: Config,
}

impl NftIndexer {
    pub async fn run(config: Config) -> Result<()> {
        let db_client = DatabaseClient::new(config.mongodb.clone()).await?;
        db_client.ensure_indexes().await?;

        let events_reader = Arc::new(EventsReader::new(&config.network.rpc_url).await?);

        let metadata_fetcher = Arc::new(MetadataFetcher::new(&config.ipfs)?);

        let collections_repo = CollectionsRepository::new(db_client.collections_collection());
        let tokens_repo = TokensRepository::new(db_client.tokens_collection());
        let state_repo = StateRepository::new(db_client.state_collection());

        let processor = EventProcessor::new(
            metadata_fetcher,
            collections_repo,
            tokens_repo,
            events_reader.clone(),
            config.network.chain_id,
        );

        let state = IndexerState::load_or_create(
            state_repo,
            config.network.chain_id,
            config.network.start_block,
        )
        .await?;

        let mut indexer = Self {
            events_reader,
            processor,
            state,
            config,
        };

        indexer.start().await
    }

    pub async fn start(&mut self) -> Result<()> {
        if self.state.is_running() {
            return Err(IndexerError::AlreadyRunning);
        }

        self.state.set_running(true);
        tracing::info!(
            "Starting NFT indexer for chain {}",
            self.config.network.chain_id
        );

        let ctrl_c = tokio::signal::ctrl_c();
        tokio::pin!(ctrl_c);

        loop {
            tokio::select! {
                _ = &mut ctrl_c => {
                    tracing::info!("Received shutdown signal, stopping indexer...");
                    self.state.set_running(false);
                    break;
                }
                result = self.index_next_batch() => {
                    if let Err(e) = result {
                        if e.is_critical() {
                            tracing::error!("Critical error in indexer: {}", e);
                            self.state.set_error(e.to_string()).await?;
                            self.state.set_running(false);
                            return Err(e);
                        } else {
                            tracing::warn!("Non-critical error in indexer: {}", e);
                        }
                    }
                }
            }

            if !self.state.is_running() {
                break;
            }

            tokio::time::sleep(Duration::from_millis(self.config.indexer.poll_interval_ms)).await;
        }

        tracing::info!("NFT indexer stopped");
        Ok(())
    }

    async fn index_next_batch(&mut self) -> Result<()> {
        let last_processed = self.state.last_processed_block();
        let current_block = self.events_reader.get_current_block().await?;

        let confirmations = self.config.network.confirmations;
        if current_block < confirmations {
            tracing::debug!("Not enough blocks for confirmations");
            return Ok(());
        }

        let safe_block = current_block - confirmations;

        if last_processed >= safe_block {
            tracing::debug!("Already processed up to safe block {}", safe_block);
            return Ok(());
        }

        let from_block = last_processed + 1;
        let to_block = std::cmp::min(from_block + self.config.network.batch_size - 1, safe_block);

        tracing::info!("Indexing blocks {} to {}", from_block, to_block);

        let target_contracts = if self.config.indexer.target_contracts.is_empty() {
            None
        } else {
            Some(
                self.config
                    .indexer
                    .target_contracts
                    .iter()
                    .filter_map(|addr| addr.parse::<Address>().ok())
                    .collect(),
            )
        };

        let events = self
            .events_reader
            .fetch_events(from_block, to_block, target_contracts)
            .await?;

        tracing::info!(
            "Found {} events in blocks {} to {}",
            events.len(),
            from_block,
            to_block
        );

        let new_contracts = 0u64;
        let mut new_tokens = 0u64;

        for event in events {
            match self.processor.process_event(event).await {
                Ok(_) => {
                    new_tokens += 1;
                }
                Err(e) => {
                    tracing::error!("Failed to process event: {}", e);
                }
            }
        }

        self.state.update_last_block(to_block).await?;
        if new_tokens > 0 {
            self.state
                .increment_stats(new_contracts, new_tokens)
                .await?;
        }

        tracing::info!(
            "Processed blocks {} to {}, found {} new tokens",
            from_block,
            to_block,
            new_tokens
        );

        Ok(())
    }
}
