use thiserror::Error;

#[derive(Debug, Error)]
pub enum IndexerError {
    #[error("Database error: {0}")]
    Database(#[from] mongodb::error::Error),

    #[error("RPC provider error: {0}")]
    Provider(#[from] ethers::providers::ProviderError),

    #[error("Contract error: {0}")]
    Contract(
        #[from]
        ethers::contract::ContractError<ethers::providers::Provider<ethers::providers::Http>>,
    ),

    #[error("Metadata fetch error: {0}")]
    MetadataFetch(String),

    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("HTTP request error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON parsing error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("BSON serialization error: {0}")]
    Bson(#[from] mongodb::bson::ser::Error),

    #[error("BSON document error: {0}")]
    BsonDocument(#[from] mongodb::bson::document::ValueAccessError),

    #[error("Invalid URI: {0}")]
    InvalidUri(String),

    #[error("Invalid address: {0}")]
    InvalidAddress(String),

    #[error("Invalid token type")]
    InvalidTokenType,

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Join error: {0}")]
    Join(#[from] tokio::task::JoinError),

    #[error("Indexer is already running")]
    AlreadyRunning,

    #[error("Indexer is not running")]
    NotRunning,

    #[error("Critical error: {0}")]
    Critical(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, IndexerError>;

impl IndexerError {
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            IndexerError::Provider(_)
                | IndexerError::Http(_)
                | IndexerError::MetadataFetch(_)
                | IndexerError::Database(_)
        )
    }

    pub fn is_critical(&self) -> bool {
        matches!(self, IndexerError::Database(_) | IndexerError::Critical(_))
    }
}
