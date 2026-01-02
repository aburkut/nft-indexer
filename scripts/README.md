# Scripts

Utility scripts for development and testing.

## Available Scripts

### `lint.sh`

Runs code quality checks:
- Code formatting check (`cargo fmt`)
- Clippy linter (`cargo clippy`)

**Usage:**
```bash
./scripts/lint.sh
```

**What it checks:**
- ✅ Code is properly formatted
- ✅ No Clippy warnings (except allowed: dead_code, unused_imports)

**Exit codes:**
- `0` - All checks passed
- `1` - One or more checks failed

---

### `run-tests.sh`

Runs all tests with automatic MongoDB setup:
- Starts test MongoDB via docker-compose
- Runs unit tests
- Runs integration tests
- Stops and cleans up MongoDB

**Usage:**
```bash
./scripts/run-tests.sh
```

**What it does:**
1. Starts MongoDB container on port 27018
2. Waits for MongoDB to be ready
3. Runs unit tests (`cargo test --lib`)
4. Runs integration tests (`cargo test --test db_integration_tests`)
5. Stops and removes MongoDB container

**Requirements:**
- Docker and Docker Compose must be installed
- Port 27018 must be available

**Exit codes:**
- `0` - All tests passed
- `1` - One or more tests failed

---

## Running Scripts

All scripts should be executed from the project root:

```bash
# Correct
./scripts/lint.sh
./scripts/run-tests.sh

# Incorrect (don't run from scripts/ directory)
cd scripts && ./lint.sh  # ❌
```

## Making Scripts Executable

If scripts are not executable, make them executable:

```bash
chmod +x scripts/*.sh
```

## Pre-commit Hook

You can set up a pre-commit hook to automatically run these scripts:

```bash
# Create hook
cat > .git/hooks/pre-commit << 'EOF'
#!/bin/bash
set -e

echo "Running pre-commit checks..."
./scripts/lint.sh
cargo test --lib

echo "✅ All checks passed!"
EOF

# Make it executable
chmod +x .git/hooks/pre-commit
```

Now linter and unit tests will run automatically before each commit.
