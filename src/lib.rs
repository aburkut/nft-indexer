pub mod config;
pub mod error;
pub mod models;

pub mod db {
    pub mod client;
    pub mod collections;
    pub mod state;
    pub mod tokens;

    pub use client::DatabaseClient;
    pub use collections::CollectionsRepository;
    pub use state::StateRepository;
    pub use tokens::TokensRepository;
}

pub mod events_reader {
    pub mod erc1155;
    pub mod erc721;
    pub mod reader;

    pub use reader::{EventsReader, NftEvent};
}

pub mod metadata_reader {
    pub mod fetcher;
    pub mod ipfs;

    pub use fetcher::MetadataFetcher;
    pub use ipfs::IpfsResolver;
}

pub mod token_indexer {
    pub mod indexer;
    pub mod processor;
    pub mod state;

    pub use indexer::NftIndexer;
    pub use processor::EventProcessor;
    pub use state::IndexerState;
}
