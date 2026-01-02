use crate::config::MongoDbConfig;
use crate::error::Result;
use crate::models::{CollectionDocument, IndexerStateDocument, TokenDocument};
use mongodb::bson::doc;
use mongodb::{options::ClientOptions, options::IndexOptions, Client, Database, IndexModel};

#[derive(Clone)]
pub struct DatabaseClient {
    client: Client,
    database: Database,
    config: MongoDbConfig,
}

impl DatabaseClient {
    pub async fn new(config: MongoDbConfig) -> Result<Self> {
        let client_options = ClientOptions::parse(&config.uri).await?;
        let client = Client::with_options(client_options)?;
        let database = client.database(&config.database);

        Ok(Self {
            client,
            database,
            config,
        })
    }

    pub async fn ensure_indexes(&self) -> Result<()> {
        self.ensure_collections_indexes().await?;
        self.ensure_tokens_indexes().await?;
        self.ensure_state_indexes().await?;
        Ok(())
    }

    async fn ensure_collections_indexes(&self) -> Result<()> {
        let collection = self
            .database
            .collection::<CollectionDocument>(&self.config.collections_collection);

        let indexes = vec![
            IndexModel::builder()
                .keys(doc! { "contract_address": 1, "chain_id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
            IndexModel::builder().keys(doc! { "chain_id": 1 }).build(),
            IndexModel::builder().keys(doc! { "token_type": 1 }).build(),
        ];

        collection.create_indexes(indexes).await?;
        tracing::info!("Collections indexes created");
        Ok(())
    }

    async fn ensure_tokens_indexes(&self) -> Result<()> {
        let collection = self
            .database
            .collection::<TokenDocument>(&self.config.tokens_collection);

        let indexes = vec![
            IndexModel::builder()
                .keys(doc! { "contract_address": 1, "token_id": 1, "chain_id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
            IndexModel::builder().keys(doc! { "owner": 1 }).build(),
            IndexModel::builder()
                .keys(doc! { "contract_address": 1 })
                .build(),
            IndexModel::builder().keys(doc! { "chain_id": 1 }).build(),
            IndexModel::builder()
                .keys(doc! { "metadata_fetched": 1 })
                .build(),
            IndexModel::builder()
                .keys(doc! { "metadata.attributes.trait_type": 1, "metadata.attributes.value": 1 })
                .build(),
        ];

        collection.create_indexes(indexes).await?;
        tracing::info!("Tokens indexes created");
        Ok(())
    }

    async fn ensure_state_indexes(&self) -> Result<()> {
        let collection = self
            .database
            .collection::<IndexerStateDocument>(&self.config.blocks_collection);

        let indexes = vec![IndexModel::builder()
            .keys(doc! { "chain_id": 1 })
            .options(IndexOptions::builder().unique(true).build())
            .build()];

        collection.create_indexes(indexes).await?;
        tracing::info!("State indexes created");
        Ok(())
    }

    pub fn collections_collection(&self) -> mongodb::Collection<CollectionDocument> {
        self.database
            .collection(&self.config.collections_collection)
    }

    pub fn tokens_collection(&self) -> mongodb::Collection<TokenDocument> {
        self.database.collection(&self.config.tokens_collection)
    }

    pub fn state_collection(&self) -> mongodb::Collection<IndexerStateDocument> {
        self.database.collection(&self.config.blocks_collection)
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn database(&self) -> &Database {
        &self.database
    }
}
