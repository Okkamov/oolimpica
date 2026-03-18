## Oolimpica – DevOps CI/CD and Deployment Guide (EN)

This document explains how to **deploy**, **verify**, and **continuously integrate** the Oolimpica system.  
It targets a DevOps / SRE engineer who is comfortable with Docker, Linux, and GitHub Actions.

---

### 1. High‑Level Overview

- **Runtime topology**
  - Rust **monolith** (`backend/monolith`) and **gateway** (`backend/gateway`)
  - Rust feature modules under `backend/modules/*`
  - Python sidecar services under `services/*` (analytics, moderation, DSL, etc.)
  - Web frontend: `frontend/web` (Nuxt 4 + Vue 3)
  - Mobile client: `mobile/flutter`
  - Shared infra: PostgreSQL + PostGIS + TimescaleDB, Redis, NATS, MinIO, Meilisearch

- **Local orchestration**
  - `infra/docker/docker-compose.yml` starts all shared infrastructure and a production‑like Nuxt image for local/staging.
  - The **application binaries** (Rust, Python, frontend dev server) are usually run from the host during development and from Docker images in staging/production.

- **CI system**
  - GitHub Actions workflow: `.github/workflows/ci.yml`
  - Jobs:
    - `rust-check` – format, lint, build, test, and audit Rust
    - `python-check` – install via `uv`, lint, type‑check, and run pytest
    - `frontend-check` – `npm ci`, type‑check, Vitest unit tests, Playwright smoke tests, and Nuxt build
    - `mobile-check` – `flutter pub get`, codegen, analyze, tests

- **CD (recommended pattern)**
  - Build Docker images for:
    - Rust monolith / gateway
    - Python services
    - Nuxt web app (static assets + Nitro server)
  - Push to a registry (e.g. GHCR)
  - Deploy to a k3s / Kubernetes cluster with:
    - Helm charts or Kustomize
    - Config via environment variables mounted from secrets/config maps

The current repository includes CI and local/staging Docker Compose; production CD is left to the operator but should follow the patterns below.

---

### 2. System Deployment – From Zero to Running

#### 2.1. Host prerequisites

- Linux host (for production, recommend Ubuntu LTS or Debian)
- Docker Engine + Docker Compose
- `docker buildx` plug‑in (for multi‑arch builds if needed)
- Optional but recommended:
  - Kubernetes cluster (k3s for small deployments)
  - Ingress controller (e.g. Traefik, NGINX)

#### 2.2. Infrastructure containers

The base infra stack lives in `infra/docker/docker-compose.yml`.

Components:

- `postgres` – PostgreSQL with PostGIS + TimescaleDB extensions
- `redis` – caching and token/session store
- `nats` – event bus for realtime
- `meilisearch` – search engine
- `minio` – S3‑compatible object storage for media
- `frontend-web` – optional containerized Nuxt web app

To start infra locally or on a single host:

```bash
cd oolimpica
make infra-up
```

To reset infra including volumes:

```bash
make infra-reset
```

> In production, you would normally move each infra component into managed services (RDS, ElastiCache, etc.) or into its own StatefulSet/Deployment on Kubernetes instead of relying on this Compose file.

#### 2.3. Database migrations

All monolith database schemas are managed via `sqlx` migrations under `backend/migrations`.

Local/staging:

```bash
cd oolimpica
make db-migrate
```

This runs (abbreviated):

```bash
cd backend && \
DATABASE_URL=postgres://oolimpica:oolimpica_dev@localhost:5432/oolimpica \
sqlx migrate run --source migrations
```

Production:

- Set `DATABASE_URL` to the production DSN.
- Run the same `sqlx migrate run` command as a one‑off **migration job** (Kubernetes Job or pipeline step) before deploying new binaries.

#### 2.4. Application services

**Rust monolith / gateway**

Local:

```bash
cd oolimpica/backend
cargo run --bin ool-monolith
# optionally in another terminal
cargo run --bin ool-gateway
```

Production (recommended):

- Build Docker images (see below) and run them as systemd services or Kubernetes Deployments:
  - `ool-monolith` – main HTTP API (`/auth`, `/activities`, `/tracking`, `/maps`, `/media`, `/scoring`, `/users`, etc.)
  - `ool-gateway` – optional edge gateway (HTTP / WebSocket)

Environment variables to provide:

- `DATABASE_URL` – Postgres connection string (must match migrations)
- `REDIS_URL` – Redis connection
- `NATS_URL` – NATS connection
- `S3_ENDPOINT`, `S3_ACCESS_KEY`, `S3_SECRET_KEY`, `S3_BUCKET` – for MinIO/media
- `JWT_SECRET` / signing keys – for auth

**Python sidecars**

The Python services are optional but expected for some advanced flows (analytics, DSL, moderation).

Install dependencies:

```bash
cd oolimpica
make services-install
```

Run services manually (example from `Makefile`):

```bash
cd services
uv run uvicorn analytics.main:app --port 8001
uv run uvicorn moderation.main:app --port 8002
```

In production:

- Package each service into its own container image.
- Run as Deployments / Pods; expose only the APIs that must be reachable from the monolith/gateway.

**Nuxt web app**

For development, use:

```bash
cd frontend/web
npm ci
npm run dev
```

For production:

```bash
cd frontend/web
npm ci
npm run build   # Nitro build to .output
```

Then either:

- Use the existing `frontend-web` service in `infra/docker/docker-compose.yml`, or
- Build a dedicated Docker image that runs `node .output/server/index.mjs` behind an ingress or reverse proxy.

**Flutter mobile**

Mobile is distributed via app stores and is **not** part of server deployment, but the backend must be reachable over HTTPS with correct CORS and auth settings.

---

### 3. CI Pipeline – Job by Job

The pipeline is defined in `.github/workflows/ci.yml`. It runs on pushes and PRs to `main` and `develop`.

#### 3.1. `rust-check` job

Purpose: guarantee Rust code quality and basic security posture.

Steps (abbreviated):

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

Notes:

- The audit step is **non‑blocking** (`|| true`) but surfaces advisories in logs.
- You can tighten this later by dropping `|| true` once the dependency tree is stabilized.

#### 3.2. `python-check` job

Purpose: keep Python sidecars healthy and type‑safe.

Key steps:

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

Notes:

- `find` filters out `.venv` to avoid “no files” errors.
- Both type checking and tests become no‑ops if there is no Python code yet.

#### 3.3. `frontend-check` job

Purpose: ensure the Nuxt 4 web app can build and its unit/E2E tests pass.

Key steps:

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

Notes:

- `npm run check` runs Nuxt typecheck + Vitest unit tests (see `package.json`).
- Playwright uses Chromium only; this keeps the CI footprint smaller.
- `npm audit` is limited to **critical** issues and is non‑blocking.

#### 3.4. `mobile-check` job

Purpose: ensure Flutter mobile builds logically (analyze) and passes tests.

Key steps:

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

Notes:

- Any uncommitted codegen changes will **fail** CI (`git diff --exit-code`), which prevents drift between models and generated files.

---

### 4. Building and Publishing Docker Images (Recommended)

Dockerfiles for production images are not yet fully fleshed out in this repo, but the recommended pattern is:

- **Monolith / Gateway**

  ```dockerfile
  FROM rust:1.84 as builder
  WORKDIR /app
  COPY backend/ .
  RUN cargo build --release --bin ool-monolith

  FROM gcr.io/distroless/cc
  COPY --from=builder /app/target/release/ool-monolith /usr/local/bin/ool-monolith
  ENTRYPOINT ["/usr/local/bin/ool-monolith"]
  ```

- **Python services**

  Use `uv` in the image for reproducible installation:

  ```dockerfile
  FROM python:3.12-slim
  WORKDIR /app
  COPY services/pyproject.toml services/uv.lock ./
  RUN pip install uv && uv sync --all-extras --frozen
  COPY services/ .
  CMD ["uv", "run", "uvicorn", "analytics.main:app", "--host", "0.0.0.0", "--port", "8001"]
  ```

- **Nuxt web**

  ```dockerfile
  FROM node:22-slim AS builder
  WORKDIR /app
  COPY frontend/web/package.json frontend/web/package-lock.json ./
  RUN npm ci
  COPY frontend/web/ .
  RUN npm run build

  FROM node:22-slim
  WORKDIR /app
  COPY --from=builder /app/.output ./.output
  ENV NITRO_PORT=3000
  ENV NITRO_HOST=0.0.0.0
  CMD ["node", ".output/server/index.mjs"]
  ```

You can then create a simple GitHub Actions **release workflow** that:

1. Runs this CI workflow.
2. On success and a tagged commit, builds and pushes the images to your registry.

---

### 5. Environment Configuration and Secrets

- Prefer **environment variables** for all config:
  - DB URLs, Redis/NATS endpoints
  - JWT secrets / keys
  - S3/MinIO credentials
  - Third‑party API keys (Strava, weather, etc.)
- In production:
  - Use a secret manager (Vault, SOPS, cloud KMS) and mount into the deployment environment.
  - Keep `.env` files only for local development and ensure they are `.gitignore`d.

Minimal local `.env` (example, **do not** commit):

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

### 6. Suggestions for Future CI/CD Enhancements

- Add a dedicated **coverage job**:
  - Rust via `cargo tarpaulin`
  - Python via `coverage.py`
  - Web via `c8 vitest`
- Add **Docker image build & push** steps on tagged releases.
- Add a **staging deployment** job that:
  - Applies Kubernetes manifests to a staging cluster.
  - Runs smoke tests (Playwright + backend health checks) against staging.
- Tighten security gates once the dependency tree is stable:
  - Make `cargo audit` and `npm audit --audit-level=high` failing conditions.
  - Add `pip-audit` for Python if you decide to manage deps via `pip` instead of `uv` only.

This should give a DevOps engineer everything needed to understand and operate the current pipeline, and a clear path to turning it into a full production‑grade CI/CD system.

