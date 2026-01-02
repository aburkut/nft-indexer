use crate::error::{IndexerError, Result};
use crate::events_reader::erc1155::IERC1155;
use crate::events_reader::erc721::IERC721;
use crate::models::TokenType;
use ethers::prelude::*;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum NftEvent {
    Erc721Transfer {
        contract: Address,
        from: Address,
        to: Address,
        token_id: U256,
        block_number: u64,
        transaction_hash: H256,
        log_index: u64,
    },
    Erc1155TransferSingle {
        contract: Address,
        operator: Address,
        from: Address,
        to: Address,
        token_id: U256,
        value: U256,
        block_number: u64,
        transaction_hash: H256,
        log_index: u64,
    },
    Erc1155TransferBatch {
        contract: Address,
        operator: Address,
        from: Address,
        to: Address,
        token_ids: Vec<U256>,
        values: Vec<U256>,
        block_number: u64,
        transaction_hash: H256,
        log_index: u64,
    },
}

pub struct EventsReader {
    provider: Arc<Provider<Http>>,
}

impl EventsReader {
    pub async fn new(rpc_url: &str) -> Result<Self> {
        let provider = Provider::<Http>::try_from(rpc_url)
            .map_err(|e| IndexerError::InvalidUri(e.to_string()))?;
        Ok(Self {
            provider: Arc::new(provider),
        })
    }

    pub fn provider(&self) -> Arc<Provider<Http>> {
        self.provider.clone()
    }

    pub async fn fetch_events(
        &self,
        from_block: u64,
        to_block: u64,
        target_contracts: Option<Vec<Address>>,
    ) -> Result<Vec<NftEvent>> {
        let mut all_events = Vec::new();

        let erc721_events = self
            .fetch_erc721_events(from_block, to_block, target_contracts.clone())
            .await?;
        all_events.extend(erc721_events);

        let erc1155_events = self
            .fetch_erc1155_events(from_block, to_block, target_contracts)
            .await?;
        all_events.extend(erc1155_events);

        all_events.sort_by(|a, b| {
            let (a_block, a_log) = match a {
                NftEvent::Erc721Transfer {
                    block_number,
                    log_index,
                    ..
                } => (*block_number, *log_index),
                NftEvent::Erc1155TransferSingle {
                    block_number,
                    log_index,
                    ..
                } => (*block_number, *log_index),
                NftEvent::Erc1155TransferBatch {
                    block_number,
                    log_index,
                    ..
                } => (*block_number, *log_index),
            };
            let (b_block, b_log) = match b {
                NftEvent::Erc721Transfer {
                    block_number,
                    log_index,
                    ..
                } => (*block_number, *log_index),
                NftEvent::Erc1155TransferSingle {
                    block_number,
                    log_index,
                    ..
                } => (*block_number, *log_index),
                NftEvent::Erc1155TransferBatch {
                    block_number,
                    log_index,
                    ..
                } => (*block_number, *log_index),
            };
            a_block.cmp(&b_block).then(a_log.cmp(&b_log))
        });

        Ok(all_events)
    }

    async fn fetch_erc721_events(
        &self,
        from_block: u64,
        to_block: u64,
        target_contracts: Option<Vec<Address>>,
    ) -> Result<Vec<NftEvent>> {
        let transfer_filter = Filter::new()
            .from_block(from_block)
            .to_block(to_block)
            .event("Transfer(address,address,uint256)");

        let filter = if let Some(contracts) = target_contracts {
            transfer_filter.address(contracts)
        } else {
            transfer_filter
        };

        let logs = self.provider.get_logs(&filter).await?;
        let mut events = Vec::new();

        for log in logs {
            if log.topics.len() == 4 {
                let from = Address::from(log.topics[1]);
                let to = Address::from(log.topics[2]);
                let token_id = U256::from(log.topics[3].as_bytes());

                events.push(NftEvent::Erc721Transfer {
                    contract: log.address,
                    from,
                    to,
                    token_id,
                    block_number: log.block_number.unwrap_or_default().as_u64(),
                    transaction_hash: log.transaction_hash.unwrap_or_default(),
                    log_index: log.log_index.unwrap_or_default().as_u64(),
                });
            }
        }

        Ok(events)
    }

    async fn fetch_erc1155_events(
        &self,
        from_block: u64,
        to_block: u64,
        target_contracts: Option<Vec<Address>>,
    ) -> Result<Vec<NftEvent>> {
        let mut events = Vec::new();

        let single_filter = Filter::new()
            .from_block(from_block)
            .to_block(to_block)
            .event("TransferSingle(address,address,address,uint256,uint256)");

        let single_filter = if let Some(ref contracts) = target_contracts {
            single_filter.address(contracts.clone())
        } else {
            single_filter
        };

        let logs = self.provider.get_logs(&single_filter).await?;
        for log in logs {
            if log.topics.len() == 4 && log.data.len() >= 64 {
                let operator = Address::from(log.topics[1]);
                let from = Address::from(log.topics[2]);
                let to = Address::from(log.topics[3]);

                let token_id = U256::from(&log.data[0..32]);
                let value = U256::from(&log.data[32..64]);

                events.push(NftEvent::Erc1155TransferSingle {
                    contract: log.address,
                    operator,
                    from,
                    to,
                    token_id,
                    value,
                    block_number: log.block_number.unwrap_or_default().as_u64(),
                    transaction_hash: log.transaction_hash.unwrap_or_default(),
                    log_index: log.log_index.unwrap_or_default().as_u64(),
                });
            }
        }

        let batch_filter = Filter::new()
            .from_block(from_block)
            .to_block(to_block)
            .event("TransferBatch(address,address,address,uint256[],uint256[])");

        let batch_filter = if let Some(contracts) = target_contracts {
            batch_filter.address(contracts)
        } else {
            batch_filter
        };

        let logs = self.provider.get_logs(&batch_filter).await?;
        for log in logs {
            if log.topics.len() == 4 {
                let operator = Address::from(log.topics[1]);
                let from = Address::from(log.topics[2]);
                let to = Address::from(log.topics[3]);

                if let Ok(decoded) = ethers::abi::decode(
                    &[
                        ethers::abi::ParamType::Array(Box::new(ethers::abi::ParamType::Uint(256))),
                        ethers::abi::ParamType::Array(Box::new(ethers::abi::ParamType::Uint(256))),
                    ],
                    &log.data,
                ) {
                    if decoded.len() == 2 {
                        if let (Some(ids), Some(values)) = (
                            decoded[0].clone().into_array(),
                            decoded[1].clone().into_array(),
                        ) {
                            let token_ids: Vec<U256> =
                                ids.into_iter().filter_map(|t| t.into_uint()).collect();
                            let token_values: Vec<U256> =
                                values.into_iter().filter_map(|t| t.into_uint()).collect();

                            events.push(NftEvent::Erc1155TransferBatch {
                                contract: log.address,
                                operator,
                                from,
                                to,
                                token_ids,
                                values: token_values,
                                block_number: log.block_number.unwrap_or_default().as_u64(),
                                transaction_hash: log.transaction_hash.unwrap_or_default(),
                                log_index: log.log_index.unwrap_or_default().as_u64(),
                            });
                        }
                    }
                }
            }
        }

        Ok(events)
    }

    pub async fn detect_token_type(&self, contract_address: Address) -> Result<TokenType> {
        let erc721_contract = IERC721::new(contract_address, self.provider.clone());
        let erc1155_contract = IERC1155::new(contract_address, self.provider.clone());

        let erc721_interface_id: [u8; 4] = [0x80, 0xac, 0x58, 0xcd];
        if let Ok(supports) = erc721_contract
            .supports_interface(erc721_interface_id)
            .call()
            .await
        {
            if supports {
                return Ok(TokenType::Erc721);
            }
        }

        let erc1155_interface_id: [u8; 4] = [0xd9, 0xb6, 0x7a, 0x26];
        if let Ok(supports) = erc1155_contract
            .supports_interface(erc1155_interface_id)
            .call()
            .await
        {
            if supports {
                return Ok(TokenType::Erc1155);
            }
        }

        Err(IndexerError::InvalidTokenType)
    }

    pub async fn get_current_block(&self) -> Result<u64> {
        Ok(self.provider.get_block_number().await?.as_u64())
    }
}
