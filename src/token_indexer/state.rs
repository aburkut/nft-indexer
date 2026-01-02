use crate::db::StateRepository;
use crate::error::Result;
use crate::models::{IndexerStateDocument, IndexerStatus};
use mongodb::bson::DateTime;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct IndexerState {
    chain_id: u64,
    last_processed_block: Arc<AtomicU64>,
    is_running: Arc<AtomicBool>,
    error_message: Arc<RwLock<Option<String>>>,
    state_repo: StateRepository,
}

impl IndexerState {
    pub async fn load_or_create(
        state_repo: StateRepository,
        chain_id: u64,
        start_block: u64,
    ) -> Result<Self> {
        let state_doc = state_repo.load(chain_id).await?;

        let last_processed_block = if let Some(doc) = state_doc {
            doc.last_processed_block
        } else {
            let new_doc = IndexerStateDocument {
                id: None,
                chain_id,
                last_processed_block: start_block,
                last_processed_timestamp: DateTime::now(),
                status: IndexerStatus::Running,
                error_message: None,
                contracts_indexed: 0,
                tokens_indexed: 0,
                metadata_pending: 0,
                updated_at: DateTime::now(),
            };
            state_repo.save(new_doc).await?;
            start_block
        };

        Ok(Self {
            chain_id,
            last_processed_block: Arc::new(AtomicU64::new(last_processed_block)),
            is_running: Arc::new(AtomicBool::new(false)),
            error_message: Arc::new(RwLock::new(None)),
            state_repo,
        })
    }

    pub fn last_processed_block(&self) -> u64 {
        self.last_processed_block.load(Ordering::SeqCst)
    }

    pub async fn update_last_block(&self, block: u64) -> Result<()> {
        self.last_processed_block.store(block, Ordering::SeqCst);
        self.state_repo
            .update_last_block(self.chain_id, block)
            .await?;
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }

    pub fn set_running(&self, running: bool) {
        self.is_running.store(running, Ordering::SeqCst);
    }

    pub async fn set_error(&self, error: String) -> Result<()> {
        let mut error_msg = self.error_message.write().await;
        *error_msg = Some(error.clone());
        self.state_repo
            .update_status(self.chain_id, IndexerStatus::Error, Some(error))
            .await?;
        Ok(())
    }

    pub async fn clear_error(&self) -> Result<()> {
        let mut error_msg = self.error_message.write().await;
        *error_msg = None;
        self.state_repo
            .update_status(self.chain_id, IndexerStatus::Running, None)
            .await?;
        Ok(())
    }

    pub async fn increment_stats(&self, contracts: u64, tokens: u64) -> Result<()> {
        self.state_repo
            .increment_stats(self.chain_id, contracts, tokens)
            .await?;
        Ok(())
    }
}
