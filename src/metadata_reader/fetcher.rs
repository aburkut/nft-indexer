use crate::config::IpfsConfig;
use crate::error::{IndexerError, Result};
use crate::metadata_reader::ipfs::IpfsResolver;
use crate::models::TokenMetadata;
use base64::Engine;
use reqwest::Client;
use std::time::Duration;

pub struct MetadataFetcher {
    http_client: Client,
    ipfs_resolver: IpfsResolver,
    max_retries: u32,
    _timeout: Duration,
}

impl MetadataFetcher {
    pub fn new(config: &IpfsConfig) -> Result<Self> {
        let http_client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .build()?;

        let ipfs_resolver = IpfsResolver::new(config.gateway_url.clone());

        Ok(Self {
            http_client,
            ipfs_resolver,
            max_retries: config.max_retries,
            _timeout: Duration::from_secs(config.timeout_seconds),
        })
    }

    pub async fn fetch_metadata(&self, token_uri: &str) -> Result<TokenMetadata> {
        if token_uri.is_empty() {
            return Err(IndexerError::InvalidUri("Empty token URI".to_string()));
        }

        let url = if token_uri.starts_with("data:application/json;base64,") {
            return self.parse_data_uri(token_uri);
        } else if token_uri.starts_with("data:application/json,") {
            return self.parse_inline_json(token_uri);
        } else {
            self.ipfs_resolver.resolve_uri(token_uri)?
        };

        self.fetch_with_retry(&url).await
    }

    async fn fetch_with_retry(&self, url: &str) -> Result<TokenMetadata> {
        let mut last_error = None;

        for attempt in 0..=self.max_retries {
            if attempt > 0 {
                let delay = Duration::from_secs(2u64.pow(attempt.min(5)));
                tokio::time::sleep(delay).await;
                tracing::debug!("Retry attempt {}/{} for {}", attempt, self.max_retries, url);
            }

            match self.fetch_json(url).await {
                Ok(metadata) => return Ok(metadata),
                Err(e) => {
                    last_error = Some(e);
                    tracing::warn!("Failed to fetch metadata from {}: {:?}", url, last_error);
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            IndexerError::MetadataFetch(format!("Failed to fetch from {}", url))
        }))
    }

    async fn fetch_json(&self, url: &str) -> Result<TokenMetadata> {
        let response = self.http_client.get(url).send().await?;

        if !response.status().is_success() {
            return Err(IndexerError::MetadataFetch(format!(
                "HTTP {} for {}",
                response.status(),
                url
            )));
        }

        let text = response.text().await?;
        let metadata: TokenMetadata = serde_json::from_str(&text)
            .map_err(|e| IndexerError::MetadataFetch(format!("JSON parse error: {}", e)))?;

        Ok(metadata)
    }

    fn parse_data_uri(&self, uri: &str) -> Result<TokenMetadata> {
        let data = uri.trim_start_matches("data:application/json;base64,");
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| IndexerError::MetadataFetch(format!("Base64 decode error: {}", e)))?;
        let text = String::from_utf8(decoded)
            .map_err(|e| IndexerError::MetadataFetch(format!("UTF-8 decode error: {}", e)))?;
        let metadata: TokenMetadata = serde_json::from_str(&text)?;
        Ok(metadata)
    }

    fn parse_inline_json(&self, uri: &str) -> Result<TokenMetadata> {
        let json = uri.trim_start_matches("data:application/json,");
        let decoded = urlencoding::decode(json)
            .map_err(|e| IndexerError::MetadataFetch(format!("URL decode error: {}", e)))?;
        let metadata: TokenMetadata = serde_json::from_str(&decoded)?;
        Ok(metadata)
    }
}
