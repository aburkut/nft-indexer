.PHONY: help build run stop logs clean test fmt clippy setup docker-build docker-up docker-down docker-logs

# Default target
help:
	@echo "NFT Indexer - Available commands:"
	@echo ""
	@echo "  Setup:"
	@echo "    make setup          - Initial setup (copy .env, install deps)"
	@echo ""
	@echo "  Local development:"
	@echo "    make build          - Build the project"
	@echo "    make run            - Run the indexer locally"
	@echo "    make test           - Run tests"
	@echo "    make fmt            - Format code"
	@echo "    make clippy         - Run clippy linter"
	@echo ""
	@echo "  Docker:"
	@echo "    make docker-build   - Build Docker image"
	@echo "    make docker-up      - Start all services with Docker Compose"
	@echo "    make docker-down    - Stop all services"
	@echo "    make docker-logs    - View logs from all services"
	@echo "    make docker-restart - Restart indexer service"
	@echo "    make docker-rebuild - Rebuild and restart indexer"
	@echo ""
	@echo "  Cleanup:"
	@echo "    make clean          - Clean build artifacts"
	@echo "    make docker-clean   - Remove Docker volumes and containers"

# Setup
setup:
	@echo "Setting up NFT Indexer..."
	@if [ ! -f .env ]; then \
		cp .env.docker .env; \
		echo "Created .env file from .env.docker"; \
		echo "Please edit .env and add your RPC endpoint!"; \
	else \
		echo ".env file already exists"; \
	fi

# Local development
build:
	cargo build --release

run:
	cargo run --release

test:
	cargo test

fmt:
	cargo fmt

clippy:
	cargo clippy -- -D warnings

clean:
	cargo clean

# Docker commands
docker-build:
	docker-compose build

docker-up:
	@if [ ! -f .env ]; then \
		echo "Error: .env file not found. Run 'make setup' first."; \
		exit 1; \
	fi
	docker-compose up -d
	@echo ""
	@echo "Services started successfully!"
	@echo "  - NFT Indexer: running"
	@echo "  - MongoDB: mongodb://localhost:27017"
	@echo "  - Mongo Express UI: http://localhost:8081 (admin/admin)"
	@echo ""
	@echo "View logs: make docker-logs"

docker-down:
	docker-compose down

docker-logs:
	docker-compose logs -f

docker-restart:
	docker-compose restart nft-indexer

docker-rebuild:
	docker-compose up -d --build nft-indexer

docker-clean:
	docker-compose down -v
	@echo "All containers and volumes removed"

# Development helpers
watch:
	cargo watch -x run

mongo-shell:
	docker-compose exec mongodb mongosh -u admin -p password

check-rpc:
	@if [ -z "$(RPC_URL)" ]; then \
		echo "Usage: make check-rpc RPC_URL=https://..."; \
		exit 1; \
	fi
	@curl -s -X POST -H "Content-Type: application/json" \
		--data '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}' \
		$(RPC_URL) | jq .
