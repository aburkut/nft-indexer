#!/bin/bash

set -e

echo "🔍 Running Rust linters..."
echo ""

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Formatting check
echo "📝 Checking code formatting..."
if cargo fmt --all -- --check; then
    echo -e "${GREEN}✅ Formatting check passed!${NC}"
else
    echo -e "${RED}❌ Formatting check failed!${NC}"
    echo -e "${YELLOW}Run 'cargo fmt' to fix formatting issues${NC}"
    exit 1
fi

echo ""

# Clippy
echo "📎 Running Clippy..."
if cargo clippy --all-targets --all-features -- -D warnings -A dead_code -A unused_imports; then
    echo -e "${GREEN}✅ Clippy passed!${NC}"
else
    echo -e "${RED}❌ Clippy found issues!${NC}"
    exit 1
fi

echo ""
echo -e "${GREEN}✨ All lint checks passed!${NC}"
