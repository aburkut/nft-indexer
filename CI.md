# Continuous Integration (CI)

## GitHub Actions Workflow

Проект использует GitHub Actions для автоматической проверки кода при каждом пуше и pull request.

### Этапы CI

#### 1. **Форматирование (`fmt`)**
Проверка форматирования кода с помощью `rustfmt`:
```bash
cargo fmt --all -- --check
```

**Локальный запуск:**
```bash
cargo fmt
```

#### 2. **Линтер (`clippy`)**
Статический анализ кода с помощью `clippy`:
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

**Локальный запуск:**
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

#### 3. **Юнит-тесты (`test-unit`)**
Запуск unit-тестов:
```bash
cargo test --lib
```

**Результат:** 18 тестов
- 8 тестов для моделей
- 10 тестов для IPFS resolver

#### 4. **Интеграционные тесты (`test-integration`)**
Запуск интеграционных тестов с MongoDB:
```bash
MONGODB_TEST_URI=mongodb://localhost:27018 cargo test --test db_integration_tests
```

**Результат:** 6 тестов
- Тесты для репозиториев коллекций и токенов
- Проверка idempotency операций
- Тест на предотвращение конфликта `first_indexed_at`

MongoDB запускается как GitHub Actions service container.

#### 5. **Сборка (`build`)**
Финальная сборка release-версии:
```bash
cargo build --release
```

Артефакт (`nft-indexer` binary) сохраняется на 7 дней.

---

## Локальный запуск CI проверок

### Весь CI локально (рекомендуется перед коммитом)

```bash
# 1. Форматирование
cargo fmt

# 2. Линтер и форматирование вместе
./lint.sh

# 3. Все тесты
./run-tests.sh
```

### Пошагово

**1. Проверка форматирования:**
```bash
cargo fmt --all -- --check  # Только проверка
cargo fmt                   # Исправить форматирование
```

**2. Линтер:**
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

**3. Юнит-тесты:**
```bash
cargo test --lib
```

**4. Интеграционные тесты:**
```bash
docker-compose -f docker-compose.test.yml up -d
MONGODB_TEST_URI=mongodb://localhost:27018 cargo test --test db_integration_tests
docker-compose -f docker-compose.test.yml down -v
```

---

## Скрипты

### `lint.sh`
Проверяет форматирование и запускает Clippy:
```bash
./lint.sh
```

Включает:
- ✅ `cargo fmt --all -- --check`
- ✅ `cargo clippy --all-targets --all-features -- -D warnings`

### `run-tests.sh`
Запускает все тесты с автоматическим управлением MongoDB:
```bash
./run-tests.sh
```

Включает:
- ✅ Запуск тестового MongoDB через docker-compose
- ✅ Юнит-тесты
- ✅ Интеграционные тесты
- ✅ Остановка и очистка MongoDB

---

## Кэширование

GitHub Actions использует кэширование для ускорения сборки:

- **Cargo registry cache**: `~/.cargo/registry/index`
- **Build cache**: `target/`

Ключи кэша основаны на `Cargo.lock`.

---

## Требования для успешного прохождения CI

- ✅ Код должен быть отформатирован (`cargo fmt`)
- ✅ Clippy не должен выдавать warnings
- ✅ Все 18 юнит-тестов должны проходить
- ✅ Все 6 интеграционных тестов должны проходить
- ✅ Проект должен собираться в release-режиме

---

## Troubleshooting

### Clippy warnings в CI

Если CI падает на этапе Clippy:
```bash
# Запустите локально
cargo clippy --all-targets --all-features -- -D warnings

# Исправьте предупреждения и проверьте снова
cargo clippy --all-targets --all-features
```

### Форматирование не проходит

```bash
# Проверить отличия
cargo fmt --all -- --check

# Автоматически исправить
cargo fmt
```

### Тесты падают локально, но проходят в CI (или наоборот)

1. Убедитесь, что используете ту же версию Rust:
   ```bash
   rustc --version
   ```

2. Очистите кэш и пересоберите:
   ```bash
   cargo clean
   cargo test
   ```

3. Проверьте версию MongoDB (должна быть 7.x)

---

## Статус CI

Статус последней сборки можно посмотреть:
- В GitHub репозитории во вкладке "Actions"
- В badge в README (если добавлен)

### Добавить badge в README:

```markdown
[![CI](https://github.com/<username>/<repo>/actions/workflows/ci.yml/badge.svg)](https://github.com/<username>/<repo>/actions/workflows/ci.yml)
```

---

## Автоматизация

### Pre-commit hook (опционально)

Создайте `.git/hooks/pre-commit`:
```bash
#!/bin/bash
set -e

echo "Running pre-commit checks..."
./lint.sh
cargo test --lib

echo "✅ All checks passed!"
```

Сделайте исполняемым:
```bash
chmod +x .git/hooks/pre-commit
```

Теперь перед каждым коммитом будут запускаться линтер и юнит-тесты.

---

## Дальнейшие улучшения

- [ ] Добавить coverage reporting (tarpaulin/codecov)
- [ ] Добавить security audit (`cargo audit`)
- [ ] Добавить dependency updates check (Dependabot)
- [ ] Добавить benchmark tests
- [ ] Добавить multi-platform builds (Linux, macOS, Windows)
