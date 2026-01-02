# NFT Indexer [![CI](https://github.com/aburkut/nft-indexer/actions/workflows/ci.yml/badge.svg)](https://github.com/aburkut/nft-indexer/actions/workflows/ci.yml)


NFT indexer for EVM-compatible blockchains with support for ERC-721 and ERC-1155 standards and MongoDB storage.

## Features

- Index ERC-721 and ERC-1155 NFT tokens
- Support for any EVM-compatible networks (Ethereum, Polygon, BSC, etc.)
- Automatic metadata fetching from tokenURI (HTTP/IPFS)
- Transfer history storage
- Token ownership tracking
- Resume indexing from last processed block
- Asynchronous metadata fetching with retry logic

## Architecture

```
src/
├── events_reader/       # Read Transfer events from blockchain
├── metadata_reader/     # Fetch metadata via HTTP/IPFS
├── token_indexer/       # Coordinate indexing and process events
├── db/                  # MongoDB repositories
├── config.rs            # Configuration loading
├── error.rs             # Error types
└── models.rs            # Data models (MongoDB documents)
```

## Requirements

- Rust 1.70+
- MongoDB 4.0+
- RPC endpoint for EVM-compatible network (Infura, Alchemy, local node, etc.)

## Installation and Setup

### 1. Clone and Build

```bash
git clone <repository-url>
cd nft-indexer
cargo build --release
```

### 2. Configuration Setup

Copy `.env.example` to `.env` and configure environment variables:

```bash
cp .env.example .env
```

Edit `config/default.toml` or use environment variables:

```toml
[network]
rpc_url = "https://mainnet.infura.io/v3/YOUR_KEY"  # RPC endpoint
chain_id = 1                                         # Chain ID (1 = Ethereum Mainnet)
start_block = 18000000                               # Starting block for indexing
batch_size = 1000                                    # Number of blocks per batch
confirmations = 12                                   # Number of confirmations

[mongodb]
uri = "mongodb://localhost:27017"
database = "nft_indexer"

[ipfs]
gateway_url = "https://ipfs.io/ipfs/"
timeout_seconds = 30
max_retries = 3

[indexer]
target_contracts = []        # Empty array = index all contracts
metadata_workers = 10        # Number of metadata workers
poll_interval_ms = 5000      # Interval to check for new blocks

[logging]
level = "info"
format = "json"
```

### 3. Run with Docker (Recommended)

Easiest way to run the indexer with MongoDB using Makefile:

```bash
# Initial setup (creates .env file)
make setup

# Edit .env and specify your RPC endpoint
nano .env

# Start all services
make docker-up

# View logs
make docker-logs

# Stop services
make docker-down
```

Or using docker-compose directly:

```bash
# Copy configuration file
cp .env.docker .env

# Edit .env and specify your RPC endpoint
nano .env

# Start all services
docker-compose up -d

# View logs
docker-compose logs -f nft-indexer

# Stop services
docker-compose down
```

Docker Compose will start:
- **MongoDB** on port 27017
- **NFT Indexer** - main application
- **Mongo Express** (optional) - MongoDB UI on port 8081

Access Mongo Express: http://localhost:8081 (login/password: admin/admin)

### 4. Run without Docker

#### 4.1. Start MongoDB

```bash
# Using Docker
docker run -d -p 27017:27017 --name mongodb mongo:latest

# Or install MongoDB locally
```

#### 4.2. Start the Indexer

```bash
cargo run --release
```

## MongoDB Schema

### Collection `collections`

NFT collection information:

```javascript
{
  contract_address: "0x...",
  chain_id: 1,
  name: "Bored Ape Yacht Club",
  symbol: "BAYC",
  token_type: "ERC721",  // or "ERC1155"
  first_indexed_at: ISODate,
  last_updated_at: ISODate
}
```

### Collection `tokens`

Token information:

```javascript
{
  contract_address: "0x...",
  token_id: "1234",
  chain_id: 1,
  token_type: "ERC721",
  owner: "0x...",
  token_uri: "ipfs://...",
  metadata: {
    name: "Bored Ape #1234",
    description: "...",
    image: "ipfs://...",
    attributes: [
      { trait_type: "Background", value: "Blue" }
    ]
  },
  metadata_fetched: true,
  transfer_history: [
    {
      from: "0x...",
      to: "0x...",
      block_number: 12345678,
      transaction_hash: "0x...",
      timestamp: ISODate
    }
  ]
}
```

### Collection `indexer_state`

Indexer state:

```javascript
{
  chain_id: 1,
  last_processed_block: 18500000,
  status: "running",
  contracts_indexed: 150,
  tokens_indexed: 50000,
  updated_at: ISODate
}
```

## Usage Examples

### Index Specific Contracts

Edit `config/default.toml`:

```toml
[indexer]
target_contracts = [
    "0xBC4CA0EdA7647A8aB7C2061c2E118A18a936f13D",  # BAYC
    "0xb47e3cd837dDF8e4c57F05d70Ab865de6e193BBB"   # CryptoPunks
]
```

### Using Environment Variables

```bash
export NETWORK__RPC_URL="https://polygon-rpc.com"
export NETWORK__CHAIN_ID=137
export NETWORK__START_BLOCK=0
cargo run --release
```

### Query Data from MongoDB

```javascript
// Get all NFTs owned by an address
db.tokens.find({ owner: "0x..." })

// Get NFTs from a specific collection
db.tokens.find({ contract_address: "0x..." })

// Find NFTs with specific attribute
db.tokens.find({
  "metadata.attributes": {
    $elemMatch: {
      trait_type: "Background",
      value: "Blue"
    }
  }
})
```

## Logging

The indexer uses structured logging. Configure level via `RUST_LOG`:

```bash
RUST_LOG=debug cargo run
```

Output formats:
- `json` - structured JSON (for production)
- `pretty` - human-readable format (for development)

## Error Handling

The indexer uses error handling strategy:

- **Transient errors** (temporary RPC/IPFS issues): automatic retry with exponential backoff
- **Permanent errors** (invalid metadata): logged but don't stop indexing
- **Critical errors** (database issues): stop the indexer

## Performance

- Batch processing to optimize RPC requests
- Asynchronous metadata fetching (configurable number of workers)
- Checkpoint after each batch for resumability
- MongoDB indexes for fast queries

## Docker Commands

The project includes Makefile for simplified operations. All available commands:

```bash
make help
```

### Main Commands

```bash
# Initial setup
make setup

# Start all services
make docker-up

# Stop all services
make docker-down

# View logs
make docker-logs

# Restart indexer
make docker-restart

# Rebuild and restart after code changes
make docker-rebuild

# Clean all data
make docker-clean

# Connect to MongoDB shell
make mongo-shell
```

### Low-level docker-compose Commands

```bash
# All services
docker-compose logs -f

# Indexer only
docker-compose logs -f nft-indexer

# MongoDB only
docker-compose logs -f mongodb

# Restart all services
docker-compose restart

# Restart indexer only
docker-compose restart nft-indexer

# Rebuild and restart indexer
docker-compose up -d --build nft-indexer

# Stop and remove all containers and volumes
docker-compose down -v
```

## Development

### Run Tests

```bash
cargo test
```

### Format Code

```bash
cargo fmt
```

### Code Linting

```bash
cargo clippy
```

### Local Development with Hot Reload

```bash
# Install cargo-watch
cargo install cargo-watch

# Run with automatic rebuild
cargo watch -x run
```

## Troubleshooting

### Indexer Cannot Connect to RPC

Check that RPC endpoint is available and valid API key is specified in `.env`:

```bash
# Check connection
curl -X POST -H "Content-Type: application/json" \
  --data '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}' \
  YOUR_RPC_URL
```

### MongoDB Won't Start

```bash
# Check MongoDB logs
docker-compose logs mongodb

# Clean volumes and restart
docker-compose down -v
docker-compose up -d
```

### Metadata Not Loading from IPFS

- Increase `IPFS__TIMEOUT_SECONDS` and `IPFS__MAX_RETRIES` in `.env`
- Try different IPFS gateway (e.g., `https://cloudflare-ipfs.com/ipfs/`)
- Check that gateway is accessible from Docker container

## License

MIT
