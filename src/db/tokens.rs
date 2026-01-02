use crate::error::Result;
use crate::models::{TokenDocument, TokenMetadata, TransferRecord};
use mongodb::bson::doc;
use mongodb::options::UpdateOptions;
use mongodb::Collection;

#[derive(Clone)]
pub struct TokensRepository {
    collection: Collection<TokenDocument>,
}

impl TokensRepository {
    pub fn new(collection: Collection<TokenDocument>) -> Self {
        Self { collection }
    }

    pub async fn upsert(&self, doc: TokenDocument) -> Result<()> {
        let filter = doc! {
            "contract_address": &doc.contract_address,
            "token_id": &doc.token_id,
            "chain_id": doc.chain_id as i64,
        };

        let update = doc! {
            "$set": {
                "contract_address": &doc.contract_address,
                "token_id": &doc.token_id,
                "chain_id": doc.chain_id as i64,
                "token_type": mongodb::bson::to_bson(&doc.token_type)?,
                "owner": &doc.owner,
                "token_uri": mongodb::bson::to_bson(&doc.token_uri)?,
                "metadata": mongodb::bson::to_bson(&doc.metadata)?,
                "metadata_fetched": doc.metadata_fetched,
                "metadata_fetch_error": mongodb::bson::to_bson(&doc.metadata_fetch_error)?,
                "amount": mongodb::bson::to_bson(&doc.amount)?,
                "transfer_history": mongodb::bson::to_bson(&doc.transfer_history)?,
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

    pub async fn find_by_id(
        &self,
        contract_address: &str,
        token_id: &str,
        chain_id: u64,
    ) -> Result<Option<TokenDocument>> {
        let filter = doc! {
            "contract_address": contract_address,
            "token_id": token_id,
            "chain_id": chain_id as i64,
        };

        Ok(self.collection.find_one(filter).await?)
    }

    pub async fn add_transfer(
        &self,
        contract_address: &str,
        token_id: &str,
        chain_id: u64,
        transfer: TransferRecord,
    ) -> Result<()> {
        let filter = doc! {
            "contract_address": contract_address,
            "token_id": token_id,
            "chain_id": chain_id as i64,
        };

        let update = doc! {
            "$push": { "transfer_history": mongodb::bson::to_document(&transfer)? },
            "$set": {
                "owner": &transfer.to,
                "last_updated_at": mongodb::bson::DateTime::now(),
            },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }

    pub async fn update_owner(
        &self,
        contract_address: &str,
        token_id: &str,
        chain_id: u64,
        new_owner: &str,
    ) -> Result<()> {
        let filter = doc! {
            "contract_address": contract_address,
            "token_id": token_id,
            "chain_id": chain_id as i64,
        };

        let update = doc! {
            "$set": {
                "owner": new_owner,
                "last_updated_at": mongodb::bson::DateTime::now(),
            },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }

    pub async fn update_metadata(
        &self,
        contract_address: &str,
        token_id: &str,
        chain_id: u64,
        metadata: TokenMetadata,
    ) -> Result<()> {
        let filter = doc! {
            "contract_address": contract_address,
            "token_id": token_id,
            "chain_id": chain_id as i64,
        };

        let update = doc! {
            "$set": {
                "metadata": mongodb::bson::to_document(&metadata)?,
                "metadata_fetched": true,
                "metadata_fetch_error": null,
                "last_updated_at": mongodb::bson::DateTime::now(),
            },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }

    pub async fn mark_metadata_error(
        &self,
        contract_address: &str,
        token_id: &str,
        chain_id: u64,
        error: &str,
    ) -> Result<()> {
        let filter = doc! {
            "contract_address": contract_address,
            "token_id": token_id,
            "chain_id": chain_id as i64,
        };

        let update = doc! {
            "$set": {
                "metadata_fetch_error": error,
                "last_updated_at": mongodb::bson::DateTime::now(),
            },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }

    pub async fn find_tokens_without_metadata(&self, limit: i64) -> Result<Vec<TokenDocument>> {
        let filter = doc! {
            "metadata_fetched": false,
            "metadata_fetch_error": null,
        };

        let mut cursor = self.collection.find(filter).limit(limit).await?;
        let mut tokens = Vec::new();

        while cursor.advance().await? {
            tokens.push(cursor.deserialize_current()?);
        }

        Ok(tokens)
    }

    pub async fn update_token_uri(
        &self,
        contract_address: &str,
        token_id: &str,
        chain_id: u64,
        token_uri: &str,
    ) -> Result<()> {
        let filter = doc! {
            "contract_address": contract_address,
            "token_id": token_id,
            "chain_id": chain_id as i64,
        };

        let update = doc! {
            "$set": {
                "token_uri": token_uri,
                "last_updated_at": mongodb::bson::DateTime::now(),
            },
        };

        self.collection.update_one(filter, update).await?;

        Ok(())
    }
}
