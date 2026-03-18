## Oolimpica – Руководство по CI/CD и развёртыванию (RU)

Этот документ предназначен для **DevOps / SRE‑инженера** и описывает:

- как **развернуть систему** Oolimpica (локально, на стейдже, в проде);
- как устроен текущий **CI‑пайплайн на GitHub Actions**;
- какие шаги рекомендуется добавить для полноценного CD.

---

### 1. Общая картина

- **Состав системы**
  - Rust‑монолит `backend/monolith` и gateway `backend/gateway`
  - Модули домена в `backend/modules/*`
  - Питон‑сервисы в `services/*` (аналитика, DSL, модерация и т.п.)
  - Веб‑фронтенд: `frontend/web` (Nuxt 4 + Vue 3)
  - Мобильный клиент: `mobile/flutter`
  - Общая инфраструктура:
    - PostgreSQL + PostGIS + TimescaleDB
    - Redis
    - NATS
    - MinIO (S3‑совместимое хранилище)
    - Meilisearch

- **Локальная оркестрация**
  - Файл `infra/docker/docker-compose.yml` поднимает весь базовый стек инфраструктуры и (опционально) образ фронтенда.
  - В режиме разработки приложения (Rust, Python, Nuxt dev server) обычно запускаются **с хоста**, а в стейдже/проде – из Docker‑образов.

- **CI**
  - Один основной workflow: `.github/workflows/ci.yml`
  - Джобы:
    - `rust-check` – форматирование, Clippy, сборка, тесты, `cargo audit`
    - `python-check` – установка зависимостей через `uv`, `ruff`, `mypy`, `pytest`
    - `frontend-check` – `npm ci`, `nuxt typecheck`, Vitest, Playwright, `nuxt build`, `npm audit`
    - `mobile-check` – `flutter pub get`, `build_runner`, `flutter analyze`, `flutter test`

- **Рекомендуемый CD‑подход**
  - Сборка Docker‑образов:
    - monolith + gateway,
    - Python‑сервисы,
    - Nuxt‑приложение (Nitro server).
  - Публикация в реестр (GHCR / ECR / др.).
  - Развёртывание в k3s/Kubernetes:
    - Helm‑чарты или Kustomize,
    - конфигурация через переменные окружения и секреты.

Текущий код содержит готовый CI и docker‑compose для локали/стейджа; конкретная реализация CD остаётся за командой эксплуатации.

---

### 2. Развёртывание системы

#### 2.1. Требования к хосту

- Linux (для продакшена – Ubuntu LTS / Debian)
- Docker Engine + Docker Compose
- Плагин `docker buildx` (если нужен multi‑arch)
- Для Kubernetes‑развёртывания:
  - кластер k3s / k8s,
  - ingress‑контроллер (Traefik / NGINX).

#### 2.2. Инфраструктурные сервисы (docker‑compose)

Определены в `infra/docker/docker-compose.yml`.

Состав:

- `postgres` – PostgreSQL с PostGIS и TimescaleDB;
- `redis` – очередь/кэш;
- `nats` – шина событий;
- `meilisearch` – поиск;
- `minio` – объектное хранилище;
- `frontend-web` – контейнер с Nuxt‑приложением (опционально).

Запуск локально/на тестовом сервере:

```bash
cd oolimpica
make infra-up
```

Остановка с удалением volume:

```bash
make infra-reset
```

> В продакшене рекомендуется разносить эти компоненты на управляемые сервисы (RDS и т.п.) или отдельные StatefulSet/Deployment в кластере Kubernetes, а `docker-compose` использовать только для локальной разработки.

#### 2.3. Миграции БД

Все схемы для монолита находятся в `backend/migrations` и применяются через `sqlx`.

Локально/стейдж:

```bash
cd oolimpica
make db-migrate
```

В продакшене:

- настраиваем `DATABASE_URL` на боевую БД;
- запускаем `sqlx migrate run --source migrations` в отдельном **migration job** до выката новых бинарников.

#### 2.4. Сервисы приложения

**Rust monolith и gateway**

Локальный запуск:

```bash
cd oolimpica/backend
cargo run --bin ool-monolith
# во второй консоли
cargo run --bin ool-gateway
```

В продакшене:

- собираем Docker‑образ(ы);
- разворачиваем как systemd‑сервисы или Deployments в Kubernetes.

Критичные переменные окружения:

- `DATABASE_URL` – DSN Postgres;
- `REDIS_URL`, `NATS_URL`;
- параметры MinIO/S3 (`S3_ENDPOINT`, `S3_ACCESS_KEY`, `S3_SECRET_KEY`, `S3_BUCKET`);
- ключи/секреты JWT и др.

**Python‑сервисы**

Установка зависимостей:

```bash
cd oolimpica
make services-install
```

Примеры локального запуска:

```bash
cd services
uv run uvicorn analytics.main:app --port 8001
uv run uvicorn moderation.main:app --port 8002
```

В продакшене:

- каждый сервис упаковывается в отдельный образ,
- разворачивается как Deployment/Pod,
- доступ к ним ограничивается только со стороны Rust‑монолита/gateway.

**Nuxt‑фронтенд**

Разработка:

```bash
cd frontend/web
npm ci
npm run dev
```

Продакшен‑сборка:

```bash
cd frontend/web
npm ci
npm run build   # Nitro в .output
```

Далее:

- либо используем контейнер `frontend-web` из `infra/docker/docker-compose.yml`,
- либо собираем собственный Docker‑образ и запускаем `node .output/server/index.mjs` за ingress‑контроллером.

**Flutter‑клиент**

Мобильное приложение доставляется через магазины и не является частью серверного развёртывания. Важно лишь, чтобы backend был доступен по HTTPS и корректно настроен CORS/Auth.

---

### 3. CI‑пайплайн на GitHub Actions

Workflow: `.github/workflows/ci.yml`. Триггеры – пуши и pull request в ветки `main` и `develop`.

#### 3.1. Джоба `rust-check`

Задача: кодстайл, линтинг, сборка, тесты и базовый аудит зависимостей Rust.

Основные шаги:

```yaml
defaults:
  run:
    working-directory: backend

steps:
  - uses: actions/checkout@v4
  - uses: dtolnay/rust-toolchain@stable
    with:
      components: clippy, rustfmt
  - uses: Swatinem/rust-cache@v2
    with:
      workspaces: backend

  - name: Check formatting
    run: cargo fmt --all -- --check

  - name: Clippy
    run: cargo clippy --all-targets --all-features -- -D warnings

  - name: Build
    run: cargo build --all-targets

  - name: Test
    run: cargo test --all-targets

  - name: Dependency audit (Rust)
    run: |
      cargo install cargo-audit --locked || true
      cargo audit || true
```

> Аудит сделан неблокирующим (`|| true`), чтобы пайплайн не «краснел» от внешних CVE. Позже можно ужесточить политику и требовать чистый `cargo audit`.

#### 3.2. Джоба `python-check`

Задача: здоровье и типобезопасность Python‑сервисов.

Ключевые шаги:

```yaml
defaults:
  run:
    working-directory: services

steps:
  - uses: actions/checkout@v4
  - uses: actions/setup-python@v5
    with:
      python-version: "3.12"

  - name: Install uv
    uses: astral-sh/setup-uv@v4

  - name: Install dependencies
    run: uv sync --all-extras

  - name: Lint
    run: uv run ruff check .

  - name: Type check
    run: |
      if find . -path './.venv' -prune -o \( -name "*.py" -o -name "*.pyi" \) -print | grep -q .; then
        uv run mypy .
      else
        echo "No Python files found; skipping mypy."
      fi

  - name: Test
    run: |
      if find . -path './.venv' -prune -o \( -name "test_*.py" -o -path "*/tests/*.py" \) -print | grep -q .; then
        uv run pytest
      else
        echo "No Python tests found; skipping pytest."
      fi
```

#### 3.3. Джоба `frontend-check`

Задача: типобезопасность и работоспособность Nuxt 4‑фронтенда.

Основные шаги:

```yaml
defaults:
  run:
    working-directory: frontend/web

steps:
  - uses: actions/checkout@v4
  - uses: actions/setup-node@v4
    with:
      node-version: "22.22.1"
      cache: npm
      cache-dependency-path: frontend/web/package-lock.json

  - name: Install dependencies
    run: npm ci

  - name: Lint
    run: npm run lint

  - name: Check
    run: npm run check

  - name: Install Playwright browser
    run: npx playwright install --with-deps chromium

  - name: E2E smoke tests
    run: npm run test:e2e

  - name: Build
    run: npm run build

  - name: Critical dependency audit
    run: npm audit --audit-level=critical || true
```

#### 3.4. Джоба `mobile-check`

Задача: гарантировать, что Flutter‑клиент компилируется, проходит анализ и тесты.

Ключевые шаги:

```yaml
defaults:
  run:
    working-directory: mobile/flutter

steps:
  - uses: actions/checkout@v4
  - uses: subosito/flutter-action@v2
    with:
      flutter-version: "3.27.4"

  - name: Install dependencies
    run: flutter pub get

  - name: Regenerate code
    run: dart run build_runner build --delete-conflicting-outputs

  - name: Ensure generated code is committed
    run: git diff --exit-code

  - name: Analyze
    run: flutter analyze

  - name: Test
    run: flutter test
```

---

### 4. Docker‑образы и CD (рекомендации)

В репозитории нет полного набора продакшен‑Dockerfile, но рекомендуемый подход:

- собираем образы монолита/gateway на базе `rust:1.84` → `distroless`/`alpine`;
- для Python‑сервисов используем `uv` + `uv.lock` для воспроизводимых окружений;
- для Nuxt 4:
  - стадия `builder` (`npm ci`, `npm run build`),
  - рантайм с выполнением `node .output/server/index.mjs`.

Далее:

1. Отдельный release‑workflow в GitHub Actions:
   - триггер по тегу,
   - сборка и пуш образов.
2. Развёртывание в k3s/k8s:
   - Helm‑чарты или Kustomize,
   - отдельные Deployment/Service для монолита, gateway, Python‑сервисов, фронтенда,
   - секреты и конфигурация через `Secret`/`ConfigMap`.

---

### 5. Конфигурация и секреты

- Все настройки – через **переменные окружения**.
- В продакшене:
  - используйте Vault/SOPS/KMS,
  - не храните `.env` в Git.
- Для локальной разработки можно создать `.env` по примеру:

```bash
DATABASE_URL=postgres://oolimpica:oolimpica_dev@localhost:5432/oolimpica
REDIS_URL=redis://localhost:6379
NATS_URL=nats://localhost:4222
S3_ENDPOINT=http://localhost:9000
S3_ACCESS_KEY=oolimpica
S3_SECRET_KEY=oolimpica_secret
S3_BUCKET=media
JWT_SECRET=development-only-secret
NUXT_PUBLIC_API_BASE_URL=http://127.0.0.1:8080
NUXT_PUBLIC_API_MODE=mock
```

---

### 6. Что можно улучшить в CI/CD

- Добавить полноценный **coverage‑джоб**:
  - `cargo tarpaulin` для Rust,
  - `coverage.py` для Python,
  - `c8` для Vitest.
- Добавить **автоматическую сборку и публикацию образов** по релизным тегам.
- Добавить **staging‑деплой**:
  - применение манифестов в стейдж‑кластер,
  - прогон Playwright‑smoke против стейджа.
- Ужесточить безопасность:
  - сделать `cargo audit` и `npm audit --audit-level=high` обязательными,
  - рассмотреть `pip-audit` для Python (если будет переход на чистый `pip`).

Этот документ даёт DevOps‑инженеру целостную картину текущего состояния CI и развёртывания, а также направление, куда развивать CD дальше.

