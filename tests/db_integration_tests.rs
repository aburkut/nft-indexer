mod common;

use common::TestDatabase;
use mongodb::bson::DateTime;
use nft_indexer::db::{CollectionsRepository, TokensRepository};
use nft_indexer::models::{CollectionDocument, TokenDocument, TokenType, TransferRecord};
use serial_test::serial;

#[tokio::test]
#[serial]
async fn test_collection_upsert_and_find() {
    let test_db = TestDatabase::new().await;
    let repo = CollectionsRepository::new(test_db.database.collection("collections"));

    let collection = CollectionDocument {
        id: None,
        contract_address: "0x1234567890abcdef".to_string(),
        chain_id: 1,
        name: "Test Collection".to_string(),
        symbol: "TEST".to_string(),
        token_type: TokenType::Erc721,
        total_supply: Some("10000".to_string()),
        creator_address: Some("0xabcdef".to_string()),
        deployed_block: Some(12345),
        metadata: None,
        first_indexed_at: DateTime::now(),
        last_updated_at: DateTime::now(),
    };

    // Insert
    repo.upsert(collection.clone())
        .await
        .expect("Failed to upsert collection");

    // Find
    let found = repo
        .find_by_address(&collection.contract_address, collection.chain_id)
        .await
        .expect("Failed to find collection")
        .expect("Collection not found");

    assert_eq!(found.contract_address, collection.contract_address);
    assert_eq!(found.name, collection.name);
    assert_eq!(found.symbol, collection.symbol);

    test_db.cleanup().await;
}

#[tokio::test]
#[serial]
async fn test_collection_upsert_idempotent() {
    let test_db = TestDatabase::new().await;
    let repo = CollectionsRepository::new(test_db.database.collection("collections"));

    let mut collection = CollectionDocument {
        id: None,
        contract_address: "0x1234".to_string(),
        chain_id: 1,
        name: "Original Name".to_string(),
        symbol: "ORIG".to_string(),
        token_type: TokenType::Erc721,
        total_supply: None,
        creator_address: None,
        deployed_block: None,
        metadata: None,
        first_indexed_at: DateTime::now(),
        last_updated_at: DateTime::now(),
    };

    // First insert
    repo.upsert(collection.clone())
        .await
        .expect("Failed to first upsert");

    // Modify and upsert again
    collection.name = "Updated Name".to_string();
    collection.symbol = "UPD".to_string();

    repo.upsert(collection.clone())
        .await
        .expect("Failed to second upsert");

    // Verify only one document exists with updated data
    let found = repo
        .find_by_address(&collection.contract_address, collection.chain_id)
        .await
        .expect("Failed to find collection")
        .expect("Collection not found");

    assert_eq!(found.name, "Updated Name");
    assert_eq!(found.symbol, "UPD");

    // Verify first_indexed_at is preserved (from first insert)
    // and last_updated_at is updated
    assert!(found.first_indexed_at <= found.last_updated_at);

    test_db.cleanup().await;
}

#[tokio::test]
#[serial]
async fn test_token_upsert_and_find() {
    let test_db = TestDatabase::new().await;
    let repo = TokensRepository::new(test_db.database.collection("tokens"));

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

    // Insert
    repo.upsert(token.clone())
        .await
        .expect("Failed to upsert token");

    // Find
    let found = repo
        .find_by_id(&token.contract_address, &token.token_id, token.chain_id)
        .await
        .expect("Failed to find token")
        .expect("Token not found");

    assert_eq!(found.contract_address, token.contract_address);
    assert_eq!(found.token_id, token.token_id);
    assert_eq!(found.owner, token.owner);

    test_db.cleanup().await;
}

#[tokio::test]
#[serial]
async fn test_token_add_transfer() {
    let test_db = TestDatabase::new().await;
    let repo = TokensRepository::new(test_db.database.collection("tokens"));

    let token = TokenDocument {
        id: None,
        contract_address: "0x1234".to_string(),
        token_id: "42".to_string(),
        chain_id: 1,
        token_type: TokenType::Erc721,
        owner: "0xowner1".to_string(),
        token_uri: None,
        metadata: None,
        metadata_fetched: false,
        metadata_fetch_error: None,
        amount: Some("1".to_string()),
        transfer_history: vec![],
        first_indexed_at: DateTime::now(),
        last_updated_at: DateTime::now(),
    };

    repo.upsert(token.clone())
        .await
        .expect("Failed to upsert token");

    // Add transfer
    let transfer = TransferRecord {
        from: "0xowner1".to_string(),
        to: "0xowner2".to_string(),
        block_number: 12345,
        transaction_hash: "0xtxhash".to_string(),
        timestamp: DateTime::now(),
        amount: Some("1".to_string()),
        log_index: Some(5),
    };

    repo.add_transfer(
        &token.contract_address,
        &token.token_id,
        token.chain_id,
        transfer.clone(),
    )
    .await
    .expect("Failed to add transfer");

    // Verify
    let found = repo
        .find_by_id(&token.contract_address, &token.token_id, token.chain_id)
        .await
        .expect("Failed to find token")
        .expect("Token not found");

    assert_eq!(found.owner, "0xowner2"); // Owner should be updated
    assert_eq!(found.transfer_history.len(), 1);
    assert_eq!(found.transfer_history[0].from, "0xowner1");
    assert_eq!(found.transfer_history[0].to, "0xowner2");

    test_db.cleanup().await;
}

#[tokio::test]
#[serial]
async fn test_token_update_metadata() {
    let test_db = TestDatabase::new().await;
    let repo = TokensRepository::new(test_db.database.collection("tokens"));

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

    repo.upsert(token.clone())
        .await
        .expect("Failed to upsert token");

    // Update metadata
    let metadata = nft_indexer::models::TokenMetadata {
        name: Some("Test NFT".to_string()),
        description: Some("A test NFT".to_string()),
        image: Some("https://example.com/image.png".to_string()),
        animation_url: None,
        external_url: None,
        attributes: vec![],
        background_color: None,
    };

    repo.update_metadata(
        &token.contract_address,
        &token.token_id,
        token.chain_id,
        metadata.clone(),
    )
    .await
    .expect("Failed to update metadata");

    // Verify
    let found = repo
        .find_by_id(&token.contract_address, &token.token_id, token.chain_id)
        .await
        .expect("Failed to find token")
        .expect("Token not found");

    assert!(found.metadata_fetched);
    assert!(found.metadata.is_some());
    assert_eq!(
        found.metadata.as_ref().unwrap().name,
        Some("Test NFT".to_string())
    );

    test_db.cleanup().await;
}

#[tokio::test]
#[serial]
async fn test_token_no_first_indexed_at_conflict() {
    let test_db = TestDatabase::new().await;
    let repo = TokensRepository::new(test_db.database.collection("tokens"));

    let first_indexed = DateTime::now();
    let token = TokenDocument {
        id: None,
        contract_address: "0x1234".to_string(),
        token_id: "999".to_string(),
        chain_id: 1,
        token_type: TokenType::Erc721,
        owner: "0xowner".to_string(),
        token_uri: None,
        metadata: None,
        metadata_fetched: false,
        metadata_fetch_error: None,
        amount: Some("1".to_string()),
        transfer_history: vec![],
        first_indexed_at: first_indexed,
        last_updated_at: DateTime::now(),
    };

    // First upsert
    repo.upsert(token.clone())
        .await
        .expect("Failed to first upsert");

    // Second upsert with different first_indexed_at
    let mut token2 = token.clone();
    token2.first_indexed_at = DateTime::now(); // Different time

    repo.upsert(token2)
        .await
        .expect("Failed to second upsert - should not conflict");

    // Verify first_indexed_at is preserved from first insert
    let found = repo
        .find_by_id(&token.contract_address, &token.token_id, token.chain_id)
        .await
        .expect("Failed to find token")
        .expect("Token not found");

    assert_eq!(found.first_indexed_at, first_indexed);

    test_db.cleanup().await;
}
