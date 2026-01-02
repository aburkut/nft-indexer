# Quick Start

Simple guide to get the NFT indexer running in 3 minutes.

## Prerequisites

- Docker and Docker Compose
- RPC endpoint for EVM network (Infura, Alchemy, or local node)

## Getting Started

### 1. Initial Setup

```bash
# Create .env file from template
make setup

# OR manually:
cp .env.docker .env
```

### 2. Configure RPC Endpoint

Open `.env` and specify your RPC endpoint:

```bash
nano .env
```

Find and modify the line:

```bash
NETWORK__RPC_URL=https://mainnet.infura.io/v3/YOUR_INFURA_KEY
```

**Example RPC endpoints:**

- **Ethereum Mainnet (Infura):** `https://mainnet.infura.io/v3/YOUR_KEY`
- **Ethereum Mainnet (Alchemy):** `https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY`
- **Polygon:** `https://polygon-rpc.com`
- **BSC:** `https://bsc-dataseed.binance.org`
- **Local node:** `http://host.docker.internal:8545`

### 3. Configure Starting Block (Optional)

In `.env`, change the block from which indexing will start:

```bash
NETWORK__START_BLOCK=18000000
```

Recommendations:
- For testing: use a recent block (e.g., current - 1000)
- For full indexing: set to 0 (will take a long time!)
- Get current block: https://etherscan.io (for Ethereum)

### 4. Start All Services

```bash
make docker-up
```

This will start:
- MongoDB on port 27017
- NFT Indexer
- Mongo Express UI at http://localhost:8081

### 5. Verify It's Working

```bash
# View logs
make docker-logs

# You should see something like:
# INFO  nft_indexer: NFT Indexer starting...
# INFO  nft_indexer: Network: https://... (chain_id: 1)
# INFO  nft_indexer: Starting from block: 18000000
# INFO  nft_indexer: Indexing blocks 18000000 to 18000999
# INFO  nft_indexer: Found 42 events in blocks...
```

### 6. Check Data in MongoDB

Open browser: http://localhost:8081

- **Login:** admin
- **Password:** admin

Navigate to `nft_indexer` database and view collections:
- `collections` - indexed NFT collections
- `tokens` - NFT tokens with metadata
- `indexer_state` - indexer state

## Useful Commands

```bash
# View logs in real-time
make docker-logs

# Stop indexer
make docker-down

# Restart indexer
make docker-restart

# Clean all data and start fresh
make docker-clean
make docker-up

# Connect to MongoDB shell
make mongo-shell
```

## MongoDB Query Examples

After the indexer has been running for some time, you can query the data:

```javascript
// Connect via mongo-shell
make mongo-shell

// Switch to database
use nft_indexer

// View all collections
db.collections.find().pretty()

// View first 10 tokens
db.tokens.find().limit(10).pretty()

// Find tokens from specific collection
db.tokens.find({ contract_address: "0x..." }).pretty()

// Find tokens owned by address
db.tokens.find({ owner: "0x..." }).pretty()

// View indexer statistics
db.indexer_state.find().pretty()
```

## Configuration for Specific Collections

If you want to index only specific NFT collections, edit `.env`:

```bash
# Uncomment and specify contract addresses
INDEXER__TARGET_CONTRACTS=["0xBC4CA0EdA7647A8aB7C2061c2E118A18a936f13D"]
```

Examples of well-known collections:
- BAYC: `0xBC4CA0EdA7647A8aB7C2061c2E118A18a936f13D`
- CryptoPunks: `0xb47e3cd837dDF8e4c57F05d70Ab865de6e193BBB`
- Azuki: `0xED5AF388653567Af2F388E6224dC7C4b3241C544`

## Troubleshooting

### RPC Connection Error

```bash
# Check RPC availability
make check-rpc RPC_URL=https://your-rpc-url
```

### Indexer Won't Start

```bash
# View logs
make docker-logs

# Restart with cleanup
make docker-clean
make docker-up
```

### MongoDB Not Responding

```bash
# Check container status
docker-compose ps

# Restart MongoDB
docker-compose restart mongodb
```

## Next Steps

- Read full documentation in [README.md](README.md)
- Configure production settings
- Add monitoring and alerts
- Set up MongoDB backups

## Support

If you encounter issues:
1. Check logs: `make docker-logs`
2. Ensure RPC endpoint is accessible
3. Verify MongoDB is running: `docker-compose ps`
4. Open an issue in the project repository
