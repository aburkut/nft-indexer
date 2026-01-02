use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TokenType {
    #[serde(rename = "ERC721")]
    Erc721,
    #[serde(rename = "ERC1155")]
    Erc1155,
}

impl std::fmt::Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenType::Erc721 => write!(f, "ERC721"),
            TokenType::Erc1155 => write!(f, "ERC1155"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionDocument {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub contract_address: String,
    pub chain_id: u64,
    pub name: String,
    pub symbol: String,
    pub token_type: TokenType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_supply: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployed_block: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<ContractMetadata>,
    pub first_indexed_at: DateTime,
    pub last_updated_at: DateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenDocument {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub contract_address: String,
    pub token_id: String,
    pub chain_id: u64,
    pub token_type: TokenType,
    pub owner: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<TokenMetadata>,
    pub metadata_fetched: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata_fetch_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(default)]
    pub transfer_history: Vec<TransferRecord>,
    pub first_indexed_at: DateTime,
    pub last_updated_at: DateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_url: Option<String>,
    #[serde(default)]
    pub attributes: Vec<Attribute>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attribute {
    pub trait_type: String,
    pub value: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferRecord {
    pub from: String,
    pub to: String,
    pub block_number: u64,
    pub transaction_hash: String,
    pub timestamp: DateTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_index: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexerStateDocument {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub chain_id: u64,
    pub last_processed_block: u64,
    pub last_processed_timestamp: DateTime,
    pub status: IndexerStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    #[serde(default)]
    pub contracts_indexed: u64,
    #[serde(default)]
    pub tokens_indexed: u64,
    #[serde(default)]
    pub metadata_pending: u64,
    pub updated_at: DateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum IndexerStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "error")]
    Error,
}

impl std::fmt::Display for IndexerStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IndexerStatus::Running => write!(f, "running"),
            IndexerStatus::Paused => write!(f, "paused"),
            IndexerStatus::Error => write!(f, "error"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mongodb::bson;

    #[test]
    fn test_token_type_serialization() {
        let erc721 = TokenType::Erc721;
        let erc1155 = TokenType::Erc1155;

        let erc721_bson = bson::to_bson(&erc721).unwrap();
        let erc1155_bson = bson::to_bson(&erc1155).unwrap();

        assert_eq!(erc721_bson, bson::Bson::String("ERC721".to_string()));
        assert_eq!(erc1155_bson, bson::Bson::String("ERC1155".to_string()));
    }

    #[test]
    fn test_token_type_deserialization() {
        let erc721_bson = bson::Bson::String("ERC721".to_string());
        let erc1155_bson = bson::Bson::String("ERC1155".to_string());

        let erc721: TokenType = bson::from_bson(erc721_bson).unwrap();
        let erc1155: TokenType = bson::from_bson(erc1155_bson).unwrap();

        assert_eq!(erc721, TokenType::Erc721);
        assert_eq!(erc1155, TokenType::Erc1155);
    }

    #[test]
    fn test_token_type_display() {
        assert_eq!(TokenType::Erc721.to_string(), "ERC721");
        assert_eq!(TokenType::Erc1155.to_string(), "ERC1155");
    }

    #[test]
    fn test_collection_document_serialization() {
        let collection = CollectionDocument {
            id: None,
            contract_address: "0x1234".to_string(),
            chain_id: 1,
            name: "Test Collection".to_string(),
            symbol: "TEST".to_string(),
            token_type: TokenType::Erc721,
            total_supply: Some("1000".to_string()),
            creator_address: Some("0xabcd".to_string()),
            deployed_block: Some(12345),
            metadata: None,
            first_indexed_at: DateTime::now(),
            last_updated_at: DateTime::now(),
        };

        let bson_doc = bson::to_document(&collection).unwrap();
        assert_eq!(bson_doc.get_str("contract_address").unwrap(), "0x1234");
        assert_eq!(bson_doc.get_str("name").unwrap(), "Test Collection");
        assert_eq!(bson_doc.get_str("symbol").unwrap(), "TEST");
    }

    #[test]
    fn test_token_document_serialization() {
        let token = TokenDocument {
            id: None,
            contract_address: "0x1234".to_string(),
            token_id: "42".to_string(),
            chain_id: 1,
            token_type: TokenType::Erc721,
            owner: "0xowner".to_string(),
            token_uri: Some("ipfs://test".to_string()),
            metadata: None,
            metadata_fetched: false,
            metadata_fetch_error: None,
            amount: Some("1".to_string()),
            transfer_history: vec![],
            first_indexed_at: DateTime::now(),
            last_updated_at: DateTime::now(),
        };

        let bson_doc = bson::to_document(&token).unwrap();
        assert_eq!(bson_doc.get_str("token_id").unwrap(), "42");
        assert_eq!(bson_doc.get_str("owner").unwrap(), "0xowner");
        assert!(!bson_doc.get_bool("metadata_fetched").unwrap());
    }

    #[test]
    fn test_token_metadata_with_attributes() {
        let metadata = TokenMetadata {
            name: Some("Test NFT".to_string()),
            description: Some("A test NFT".to_string()),
            image: Some("https://example.com/image.png".to_string()),
            animation_url: None,
            external_url: Some("https://example.com".to_string()),
            attributes: vec![
                Attribute {
                    trait_type: "Background".to_string(),
                    value: serde_json::json!("Blue"),
                    display_type: None,
                },
                Attribute {
                    trait_type: "Rarity".to_string(),
                    value: serde_json::json!(8),
                    display_type: Some("number".to_string()),
                },
            ],
            background_color: Some("#0000FF".to_string()),
        };

        let bson_doc = bson::to_document(&metadata).unwrap();
        assert_eq!(bson_doc.get_str("name").unwrap(), "Test NFT");

        let attrs = bson_doc.get_array("attributes").unwrap();
        assert_eq!(attrs.len(), 2);
    }

    #[test]
    fn test_indexer_status_serialization() {
        let running = IndexerStatus::Running;
        let paused = IndexerStatus::Paused;
        let error = IndexerStatus::Error;

        assert_eq!(running.to_string(), "running");
        assert_eq!(paused.to_string(), "paused");
        assert_eq!(error.to_string(), "error");

        let running_bson = bson::to_bson(&running).unwrap();
        assert_eq!(running_bson, bson::Bson::String("running".to_string()));
    }

    #[test]
    fn test_transfer_record_serialization() {
        let transfer = TransferRecord {
            from: "0xfrom".to_string(),
            to: "0xto".to_string(),
            block_number: 12345,
            transaction_hash: "0xtxhash".to_string(),
            timestamp: DateTime::now(),
            amount: Some("1".to_string()),
            log_index: Some(5),
        };

        let bson_doc = bson::to_document(&transfer).unwrap();
        assert_eq!(bson_doc.get_str("from").unwrap(), "0xfrom");
        assert_eq!(bson_doc.get_str("to").unwrap(), "0xto");
        assert_eq!(bson_doc.get_i64("block_number").unwrap(), 12345);
    }
}
