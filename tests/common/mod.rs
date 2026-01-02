use mongodb::{Client, Database};

pub struct TestDatabase {
    pub database: Database,
    client: Client,
}

impl TestDatabase {
    pub async fn new() -> Self {
        let uri = std::env::var("MONGODB_TEST_URI")
            .unwrap_or_else(|_| "mongodb://localhost:27018".to_string());

        let client = Client::with_uri_str(&uri)
            .await
            .expect("Failed to create MongoDB client");

        // Используем уникальное имя базы для каждого теста
        let db_name = format!("test_nft_indexer_{}", uuid::Uuid::new_v4().simple());
        let database = client.database(&db_name);

        Self { database, client }
    }

    pub async fn cleanup(&self) {
        self.database
            .drop()
            .await
            .expect("Failed to drop test database");
    }
}

impl Drop for TestDatabase {
    fn drop(&mut self) {
        // Ensure cleanup happens even if test panics
        let db = self.database.clone();
        tokio::spawn(async move {
            let _ = db.drop().await;
        });
    }
}
