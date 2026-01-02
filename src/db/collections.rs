use crate::error::Result;
use crate::models::CollectionDocument;
use mongodb::bson::doc;
use mongodb::options::UpdateOptions;
use mongodb::Collection;

#[derive(Clone)]
pub struct CollectionsRepository {
    collection: Collection<CollectionDocument>,
}

impl CollectionsRepository {
    pub fn new(collection: Collection<CollectionDocument>) -> Self {
        Self { collection }
    }

    pub async fn upsert(&self, doc: CollectionDocument) -> Result<()> {
        let filter = doc! {
            "contract_address": &doc.contract_address,
            "chain_id": doc.chain_id as i64,
        };

        let update = doc! {
            "$set": {
                "contract_address": &doc.contract_address,
                "chain_id": doc.chain_id as i64,
                "name": &doc.name,
                "symbol": &doc.symbol,
                "token_type": mongodb::bson::to_bson(&doc.token_type)?,
                "last_updated_at": mongodb::bson::DateTime::now(),
            },
            "$setOnInsert": {
                "first_indexed_at": doc.first_indexed_at,
            },
        };

        let options = UpdateOptions::builder().upsert(true).build();

        self.collection
            .update_one(filter, update)
            .with_options(options)
            .await?;

        Ok(())
    }

    pub async fn find_by_address(
        &self,
        address: &str,
        chain_id: u64,
    ) -> Result<Option<CollectionDocument>> {
        let filter = doc! {
            "contract_address": address,
            "chain_id": chain_id as i64,
        };

        Ok(self.collection.find_one(filter).await?)
    }

    pub async fn increment_stats(&self, address: &str, chain_id: u64) -> Result<()> {
        let filter = doc! {
            "contract_address": address,
            "chain_id": chain_id as i64,
        };

        let update = doc! {
            "$inc": { "tokens_indexed": 1 },
            "$set": { "last_updated_at": mongodb::bson::DateTime::now() },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }
}
