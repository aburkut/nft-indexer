# NFT Indexer Tests

This directory contains integration tests for the NFT indexer.

## Test Structure

- `common/` - Shared test utilities and helpers
- `db_integration_tests.rs` - Integration tests for database repositories
- `metadata_fetcher_tests.rs.bak` - Tests for metadata fetching with mocked HTTP responses (disabled)

## Running Tests

### Unit Tests Only

Unit tests are embedded in source files and can be run with:

```bash
cargo test --lib
```

### Integration Tests with Docker

Integration tests require Docker to be running for MongoDB:

**Recommended: Use the test script (starts and stops MongoDB automatically):**

```bash
./scripts/run-tests.sh
```

**Manual approach:**

```bash
# 1. Start test MongoDB
docker-compose -f docker-compose.test.yml up -d

# 2. Run all integration tests
cargo test --test '*'

# 3. Run specific integration test file
cargo test --test db_integration_tests

# 4. Run specific test
cargo test --test db_integration_tests test_collection_upsert_and_find

# 5. Stop test MongoDB
docker-compose -f docker-compose.test.yml down -v
```

### Running All Tests

```bash
./scripts/run-tests.sh
```

Or manually:
```bash
docker-compose -f docker-compose.test.yml up -d
cargo test
docker-compose -f docker-compose.test.yml down -v
```

## Test Coverage

### Unit Tests
- **Models** (`src/models.rs`):
  - Token type serialization/deserialization
  - Collection document serialization
  - Token document serialization
  - Transfer record serialization
  - Indexer status serialization

- **IPFS Resolver** (`src/metadata_reader/ipfs.rs`):
  - IPFS URI resolution (ipfs://)
  - HTTP/HTTPS URI pass-through
  - Data URI handling
  - Arweave URI resolution (ar://)
  - Bare IPFS hash handling (Qm..., ba...)
  - Gateway configuration
  - Error cases

### Integration Tests
- **Database Repositories**:
  - Collection upsert and find operations
  - Collection upsert idempotency
  - Token upsert and find operations
  - Token transfer history tracking
  - Token metadata updates
  - `first_indexed_at` field preservation

- **Metadata Fetcher** (disabled):
  - Valid metadata fetching
  - HTTP error handling (404, etc.)
  - Invalid JSON handling
  - Minimal metadata parsing
  - Complete metadata with all fields
  - IPFS metadata resolution

## Notes

- Integration tests use `serial_test` to avoid conflicts when running tests in parallel
- MongoDB integration tests use docker-compose to spin up a test MongoDB instance on port 27018
- Each test gets a unique database name to avoid conflicts
- Metadata fetcher tests use wiremock to mock HTTP responses

## Troubleshooting

### Docker not available
If you get errors about Docker not being available:
```bash
# Check Docker status
docker info

# Start Docker if not running
```

### Port conflicts
If port 27018 is already in use, modify `docker-compose.test.yml` to use a different port:
```yaml
ports:
  - "27019:27017"  # Change 27018 to 27019 or any other free port
```

Then update the connection in tests or set the environment variable:
```bash
MONGODB_TEST_URI="mongodb://localhost:27019" cargo test
```

### MongoDB connection errors
If tests can't connect to MongoDB:
```bash
# Check if MongoDB container is running
docker ps | grep nft-indexer-test-mongodb

# Check MongoDB logs
docker logs nft-indexer-test-mongodb

# Restart test MongoDB
docker-compose -f docker-compose.test.yml restart
```
