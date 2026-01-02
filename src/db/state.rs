use crate::error::Result;
use crate::models::{IndexerStateDocument, IndexerStatus};
use mongodb::bson::doc;
use mongodb::options::UpdateOptions;
use mongodb::Collection;

#[derive(Clone)]
pub struct StateRepository {
    collection: Collection<IndexerStateDocument>,
}

impl StateRepository {
    pub fn new(collection: Collection<IndexerStateDocument>) -> Self {
        Self { collection }
    }

    pub async fn load(&self, chain_id: u64) -> Result<Option<IndexerStateDocument>> {
        let filter = doc! { "chain_id": chain_id as i64 };
        Ok(self.collection.find_one(filter).await?)
    }

    pub async fn save(&self, doc: IndexerStateDocument) -> Result<()> {
        let filter = doc! { "chain_id": doc.chain_id as i64 };

        let update = doc! {
            "$set": mongodb::bson::to_document(&doc)?,
        };

        let options = UpdateOptions::builder().upsert(true).build();

        self.collection
            .update_one(filter, update)
            .with_options(options)
            .await?;

        Ok(())
    }

    pub async fn update_last_block(&self, chain_id: u64, block_number: u64) -> Result<()> {
        let filter = doc! { "chain_id": chain_id as i64 };

        let update = doc! {
            "$set": {
                "last_processed_block": block_number as i64,
                "last_processed_timestamp": mongodb::bson::DateTime::now(),
                "updated_at": mongodb::bson::DateTime::now(),
            },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }

    pub async fn update_status(
        &self,
        chain_id: u64,
        status: IndexerStatus,
        error_message: Option<String>,
    ) -> Result<()> {
        let filter = doc! { "chain_id": chain_id as i64 };

        let update = doc! {
            "$set": {
                "status": status.to_string(),
                "error_message": error_message,
                "updated_at": mongodb::bson::DateTime::now(),
            },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }

    pub async fn increment_stats(&self, chain_id: u64, contracts: u64, tokens: u64) -> Result<()> {
        let filter = doc! { "chain_id": chain_id as i64 };

        let update = doc! {
            "$inc": {
                "contracts_indexed": contracts as i64,
                "tokens_indexed": tokens as i64,
            },
            "$set": {
                "updated_at": mongodb::bson::DateTime::now(),
            },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }
}
