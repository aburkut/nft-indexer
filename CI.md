# Continuous Integration (CI)

## GitHub Actions Workflow

The project uses GitHub Actions for automatic code verification on every push and pull request.

### CI Stages

#### 1. **Formatting (`fmt`)**
Code formatting check using `rustfmt`:
```bash
cargo fmt --all -- --check
```

**Local execution:**
```bash
cargo fmt
```

#### 2. **Linter (`clippy`)**
Static code analysis using `clippy`:
```bash
cargo clippy --all-targets --all-features -- -D warnings -A dead_code -A unused_imports
```

**Local execution:**
```bash
cargo clippy --all-targets --all-features -- -D warnings -A dead_code -A unused_imports
```

#### 3. **Unit Tests (`test-unit`)**
Running unit tests:
```bash
cargo test --lib
```

**Result:** 18 tests
- 8 tests for models
- 10 tests for IPFS resolver

#### 4. **Integration Tests (`test-integration`)**
Running integration tests with MongoDB:
```bash
MONGODB_TEST_URI=mongodb://localhost:27018 cargo test --test db_integration_tests
```

**Result:** 6 tests
- Tests for collections and tokens repositories
- Checking idempotency of operations
- Test preventing `first_indexed_at` conflict

MongoDB runs as a GitHub Actions service container on port 27018.
The workflow waits up to 60 seconds for MongoDB to become available before running tests.

#### 5. **Build (`build`)**
Final release build:
```bash
cargo build --release
```

Binary artifact (`nft-indexer`) is saved for 7 days.

---

## Local CI Checks

### Full CI Locally (recommended before commit)

```bash
# 1. Formatting
cargo fmt

# 2. Linter and formatting together
./scripts/lint.sh

# 3. All tests
./scripts/run-tests.sh
```

### Step by Step

**1. Format check:**
```bash
cargo fmt --all -- --check  # Check only
cargo fmt                   # Fix formatting
```

**2. Linter:**
```bash
cargo clippy --all-targets --all-features -- -D warnings -A dead_code -A unused_imports
```

**3. Unit tests:**
```bash
cargo test --lib
```

**4. Integration tests:**
```bash
docker-compose -f docker-compose.test.yml up -d
MONGODB_TEST_URI=mongodb://localhost:27018 cargo test --test db_integration_tests
docker-compose -f docker-compose.test.yml down -v
```

---

## Scripts

### `lint.sh`
Checks formatting and runs Clippy:
```bash
./scripts/lint.sh
```

Includes:
- ✅ `cargo fmt --all -- --check`
- ✅ `cargo clippy --all-targets --all-features -- -D warnings -A dead_code -A unused_imports`

### `run-tests.sh`
Runs all tests with automatic MongoDB management:
```bash
./scripts/run-tests.sh
```

Includes:
- ✅ Starting test MongoDB via docker-compose
- ✅ Unit tests
- ✅ Integration tests
- ✅ Stopping and cleaning up MongoDB

---

## Caching

GitHub Actions uses caching to speed up builds:

- **Cargo registry cache**: `~/.cargo/registry/index`
- **Build cache**: `target/`

Cache keys are based on `Cargo.lock`.

---

## Requirements for Passing CI

- ✅ Code must be formatted (`cargo fmt`)
- ✅ Clippy should not produce warnings
- ✅ All 18 unit tests must pass
- ✅ All 6 integration tests must pass
- ✅ Project must build in release mode

---

## Troubleshooting

### MongoDB timeout in CI

If integration tests hang waiting for MongoDB:
- The workflow now uses `nc` (netcat) instead of `mongosh` for connectivity check
- Timeout is set to 60 seconds (30 retries × 2 seconds)
- If it still fails, check GitHub Actions service container logs

### Clippy warnings in CI

If CI fails on Clippy stage:
```bash
# Run locally
cargo clippy --all-targets --all-features -- -D warnings -A dead_code -A unused_imports

# Fix warnings and check again
cargo clippy --all-targets --all-features
```

### Formatting doesn't pass

```bash
# Check differences
cargo fmt --all -- --check

# Auto-fix
cargo fmt
```

### Tests fail locally but pass in CI (or vice versa)

1. Make sure you're using the same Rust version:
   ```bash
   rustc --version
   ```

2. Clean cache and rebuild:
   ```bash
   cargo clean
   cargo test
   ```

3. Check MongoDB version (should be 7.x)

---

## CI Status

Latest build status can be viewed:
- In GitHub repository under "Actions" tab
- In README badge (if added)

### Add badge to README:

```markdown
[![CI](https://github.com/<username>/<repo>/actions/workflows/ci.yml/badge.svg)](https://github.com/<username>/<repo>/actions/workflows/ci.yml)
```

---

## Automation

### Pre-commit hook (optional)

Create `.git/hooks/pre-commit`:
```bash
#!/bin/bash
set -e

echo "Running pre-commit checks..."
./scripts/lint.sh
cargo test --lib

echo "✅ All checks passed!"
```

Make executable:
```bash
chmod +x .git/hooks/pre-commit
```

Now linter and unit tests will run before each commit.

---

## Further Improvements

- [ ] Add coverage reporting (tarpaulin/codecov)
- [ ] Add security audit (`cargo audit`)
- [ ] Add dependency updates check (Dependabot)
- [ ] Add benchmark tests
- [ ] Add multi-platform builds (Linux, macOS, Windows)
