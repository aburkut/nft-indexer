use crate::db::{CollectionsRepository, TokensRepository};
use crate::error::Result;
use crate::events_reader::erc1155::IERC1155;
use crate::events_reader::erc721::IERC721;
use crate::events_reader::{EventsReader, NftEvent};
use crate::metadata_reader::MetadataFetcher;
use crate::models::{CollectionDocument, TokenDocument, TokenType, TransferRecord};
use ethers::prelude::*;
use mongodb::bson::DateTime;
use std::collections::HashMap;
use std::sync::Arc;

pub struct EventProcessor {
    metadata_fetcher: Arc<MetadataFetcher>,
    collections_repo: CollectionsRepository,
    tokens_repo: TokensRepository,
    events_reader: Arc<EventsReader>,
    chain_id: u64,
    collection_cache: Arc<tokio::sync::RwLock<HashMap<Address, TokenType>>>,
}

impl EventProcessor {
    pub fn new(
        metadata_fetcher: Arc<MetadataFetcher>,
        collections_repo: CollectionsRepository,
        tokens_repo: TokensRepository,
        events_reader: Arc<EventsReader>,
        chain_id: u64,
    ) -> Self {
        Self {
            metadata_fetcher,
            collections_repo,
            tokens_repo,
            events_reader,
            chain_id,
            collection_cache: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        }
    }

    pub async fn process_event(&self, event: NftEvent) -> Result<()> {
        match event {
            NftEvent::Erc721Transfer {
                contract,
                from,
                to,
                token_id,
                block_number,
                transaction_hash,
                log_index,
            } => {
                self.process_erc721_transfer(
                    contract,
                    from,
                    to,
                    token_id,
                    block_number,
                    transaction_hash,
                    log_index,
                )
                .await
            }
            NftEvent::Erc1155TransferSingle {
                contract,
                from,
                to,
                token_id,
                value,
                block_number,
                transaction_hash,
                log_index,
                ..
            } => {
                self.process_erc1155_single(
                    contract,
                    from,
                    to,
                    token_id,
                    value,
                    block_number,
                    transaction_hash,
                    log_index,
                )
                .await
            }
            NftEvent::Erc1155TransferBatch {
                contract,
                from,
                to,
                token_ids,
                values,
                block_number,
                transaction_hash,
                log_index,
                ..
            } => {
                self.process_erc1155_batch(
                    contract,
                    from,
                    to,
                    token_ids,
                    values,
                    block_number,
                    transaction_hash,
                    log_index,
                )
                .await
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn process_erc721_transfer(
        &self,
        contract: Address,
        from: Address,
        to: Address,
        token_id: U256,
        block_number: u64,
        transaction_hash: H256,
        log_index: u64,
    ) -> Result<()> {
        self.ensure_collection_indexed(contract, TokenType::Erc721)
            .await?;

        let contract_str = format!("{:?}", contract);
        let token_id_str = token_id.to_string();
        let from_str = format!("{:?}", from);
        let to_str = format!("{:?}", to);

        let existing_token = self
            .tokens_repo
            .find_by_id(&contract_str, &token_id_str, self.chain_id)
            .await?;

        if existing_token.is_none() {
            let token_doc = TokenDocument {
                id: None,
                contract_address: contract_str.clone(),
                token_id: token_id_str.clone(),
                chain_id: self.chain_id,
                token_type: TokenType::Erc721,
                owner: to_str.clone(),
                token_uri: None,
                metadata: None,
                metadata_fetched: false,
                metadata_fetch_error: None,
                amount: Some("1".to_string()),
                transfer_history: vec![],
                first_indexed_at: DateTime::now(),
                last_updated_at: DateTime::now(),
            };

            self.tokens_repo.upsert(token_doc).await?;
            self.fetch_and_store_token_uri_721(contract, token_id, &contract_str, &token_id_str)
                .await;
        }

        let transfer = TransferRecord {
            from: from_str,
            to: to_str.clone(),
            block_number,
            transaction_hash: format!("{:?}", transaction_hash),
            timestamp: DateTime::now(),
            amount: Some("1".to_string()),
            log_index: Some(log_index),
        };

        self.tokens_repo
            .add_transfer(&contract_str, &token_id_str, self.chain_id, transfer)
            .await?;

        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn process_erc1155_single(
        &self,
        contract: Address,
        from: Address,
        to: Address,
        token_id: U256,
        value: U256,
        block_number: u64,
        transaction_hash: H256,
        log_index: u64,
    ) -> Result<()> {
        self.ensure_collection_indexed(contract, TokenType::Erc1155)
            .await?;

        let contract_str = format!("{:?}", contract);
        let token_id_str = token_id.to_string();
        let from_str = format!("{:?}", from);
        let to_str = format!("{:?}", to);
        let value_str = value.to_string();

        let existing_token = self
            .tokens_repo
            .find_by_id(&contract_str, &token_id_str, self.chain_id)
            .await?;

        if existing_token.is_none() {
            let token_doc = TokenDocument {
                id: None,
                contract_address: contract_str.clone(),
                token_id: token_id_str.clone(),
                chain_id: self.chain_id,
                token_type: TokenType::Erc1155,
                owner: to_str.clone(),
                token_uri: None,
                metadata: None,
                metadata_fetched: false,
                metadata_fetch_error: None,
                amount: Some(value_str.clone()),
                transfer_history: vec![],
                first_indexed_at: DateTime::now(),
                last_updated_at: DateTime::now(),
            };

            self.tokens_repo.upsert(token_doc).await?;
            self.fetch_and_store_token_uri_1155(contract, token_id, &contract_str, &token_id_str)
                .await;
        }

        let transfer = TransferRecord {
            from: from_str,
            to: to_str.clone(),
            block_number,
            transaction_hash: format!("{:?}", transaction_hash),
            timestamp: DateTime::now(),
            amount: Some(value_str),
            log_index: Some(log_index),
        };

        self.tokens_repo
            .add_transfer(&contract_str, &token_id_str, self.chain_id, transfer)
            .await?;

        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn process_erc1155_batch(
        &self,
        contract: Address,
        from: Address,
        to: Address,
        token_ids: Vec<U256>,
        values: Vec<U256>,
        block_number: u64,
        transaction_hash: H256,
        log_index: u64,
    ) -> Result<()> {
        for (token_id, value) in token_ids.iter().zip(values.iter()) {
            self.process_erc1155_single(
                contract,
                from,
                to,
                *token_id,
                *value,
                block_number,
                transaction_hash,
                log_index,
            )
            .await?;
        }
        Ok(())
    }

    async fn ensure_collection_indexed(
        &self,
        contract_address: Address,
        token_type: TokenType,
    ) -> Result<()> {
        {
            let cache = self.collection_cache.read().await;
            if cache.contains_key(&contract_address) {
                return Ok(());
            }
        }

        let contract_str = format!("{:?}", contract_address);

        let existing = self
            .collections_repo
            .find_by_address(&contract_str, self.chain_id)
            .await?;

        if existing.is_some() {
            let mut cache = self.collection_cache.write().await;
            cache.insert(contract_address, token_type);
            return Ok(());
        }

        let (name, symbol) = match token_type {
            TokenType::Erc721 => {
                let contract = IERC721::new(contract_address, self.events_reader.provider());
                let name = contract
                    .name()
                    .call()
                    .await
                    .unwrap_or_else(|_| "Unknown".to_string());
                let symbol = contract
                    .symbol()
                    .call()
                    .await
                    .unwrap_or_else(|_| "".to_string());
                (name, symbol)
            }
            TokenType::Erc1155 => ("ERC1155 Collection".to_string(), "".to_string()),
        };

        let collection_doc = CollectionDocument {
            id: None,
            contract_address: contract_str,
            chain_id: self.chain_id,
            name,
            symbol,
            token_type: token_type.clone(),
            total_supply: None,
            creator_address: None,
            deployed_block: None,
            metadata: None,
            first_indexed_at: DateTime::now(),
            last_updated_at: DateTime::now(),
        };

        self.collections_repo.upsert(collection_doc).await?;

        let mut cache = self.collection_cache.write().await;
        cache.insert(contract_address, token_type);

        Ok(())
    }

    async fn fetch_and_store_token_uri_721(
        &self,
        contract: Address,
        token_id: U256,
        contract_str: &str,
        token_id_str: &str,
    ) {
        let erc721 = IERC721::new(contract, self.events_reader.provider());

        match erc721.token_uri(token_id).call().await {
            Ok(uri) if !uri.is_empty() => {
                if let Err(e) = self
                    .tokens_repo
                    .update_token_uri(contract_str, token_id_str, self.chain_id, &uri)
                    .await
                {
                    tracing::error!("Failed to update token URI: {}", e);
                    return;
                }

                let metadata_fetcher = self.metadata_fetcher.clone();
                let tokens_repo = self.tokens_repo.clone();
                let contract_str = contract_str.to_string();
                let token_id_str = token_id_str.to_string();
                let chain_id = self.chain_id;

                tokio::spawn(async move {
                    match metadata_fetcher.fetch_metadata(&uri).await {
                        Ok(metadata) => {
                            if let Err(e) = tokens_repo
                                .update_metadata(&contract_str, &token_id_str, chain_id, metadata)
                                .await
                            {
                                tracing::error!("Failed to store metadata: {}", e);
                            }
                        }
                        Err(e) => {
                            tracing::warn!(
                                "Failed to fetch metadata for {}/{}: {}",
                                contract_str,
                                token_id_str,
                                e
                            );
                            if let Err(e) = tokens_repo
                                .mark_metadata_error(
                                    &contract_str,
                                    &token_id_str,
                                    chain_id,
                                    &e.to_string(),
                                )
                                .await
                            {
                                tracing::error!("Failed to mark metadata error: {}", e);
                            }
                        }
                    }
                });
            }
            Ok(_) => {
                tracing::debug!("Empty token URI for {}/{}", contract_str, token_id_str);
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to fetch token URI for {}/{}: {}",
                    contract_str,
                    token_id_str,
                    e
                );
            }
        }
    }

    async fn fetch_and_store_token_uri_1155(
        &self,
        contract: Address,
        token_id: U256,
        contract_str: &str,
        token_id_str: &str,
    ) {
        let erc1155 = IERC1155::new(contract, self.events_reader.provider());

        match erc1155.uri(token_id).call().await {
            Ok(uri) if !uri.is_empty() => {
                let uri = uri.replace("{id}", &format!("{:064x}", token_id));

                if let Err(e) = self
                    .tokens_repo
                    .update_token_uri(contract_str, token_id_str, self.chain_id, &uri)
                    .await
                {
                    tracing::error!("Failed to update token URI: {}", e);
                    return;
                }

                let metadata_fetcher = self.metadata_fetcher.clone();
                let tokens_repo = self.tokens_repo.clone();
                let contract_str = contract_str.to_string();
                let token_id_str = token_id_str.to_string();
                let chain_id = self.chain_id;

                tokio::spawn(async move {
                    match metadata_fetcher.fetch_metadata(&uri).await {
                        Ok(metadata) => {
                            if let Err(e) = tokens_repo
                                .update_metadata(&contract_str, &token_id_str, chain_id, metadata)
                                .await
                            {
                                tracing::error!("Failed to store metadata: {}", e);
                            }
                        }
                        Err(e) => {
                            tracing::warn!(
                                "Failed to fetch metadata for {}/{}: {}",
                                contract_str,
                                token_id_str,
                                e
                            );
                            if let Err(e) = tokens_repo
                                .mark_metadata_error(
                                    &contract_str,
                                    &token_id_str,
                                    chain_id,
                                    &e.to_string(),
                                )
                                .await
                            {
                                tracing::error!("Failed to mark metadata error: {}", e);
                            }
                        }
                    }
                });
            }
            Ok(_) => {
                tracing::debug!("Empty token URI for {}/{}", contract_str, token_id_str);
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to fetch URI for {}/{}: {}",
                    contract_str,
                    token_id_str,
                    e
                );
            }
        }
    }
}
