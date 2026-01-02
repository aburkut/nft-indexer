#!/bin/bash

set -e

echo "🚀 Starting test MongoDB..."
docker-compose -f docker-compose.test.yml up -d

echo "⏳ Waiting for MongoDB to be ready..."
until docker exec nft-indexer-test-mongodb mongosh --quiet --eval "db.adminCommand('ping')" > /dev/null 2>&1; do
  sleep 1
done

echo "✅ MongoDB is ready!"
echo ""
echo "🧪 Running tests..."
echo ""

# Run unit tests
echo "📦 Running unit tests..."
cargo test --lib

echo ""
echo "🔗 Running integration tests..."
# Run integration tests
MONGODB_TEST_URI="mongodb://localhost:27018" cargo test --test '*'

echo ""
echo "✅ All tests passed!"
echo ""

# Cleanup
echo "🧹 Stopping test MongoDB..."
docker-compose -f docker-compose.test.yml down -v

echo "✨ Done!"
