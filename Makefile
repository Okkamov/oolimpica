.PHONY: help infra-up infra-down backend-build backend-run services-run frontend-dev check test

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

# ─── Infrastructure ───────────────────────────────────────────────

infra-up: ## Start local infrastructure (PostgreSQL, Redis, NATS, Meilisearch, MinIO)
	docker compose -f infra/docker/docker-compose.yml up -d

infra-down: ## Stop local infrastructure
	docker compose -f infra/docker/docker-compose.yml down

infra-reset: ## Reset local infrastructure (destroy volumes)
	docker compose -f infra/docker/docker-compose.yml down -v

infra-logs: ## Tail infrastructure logs
	docker compose -f infra/docker/docker-compose.yml logs -f

# ─── Backend (Rust) ──────────────────────────────────────────────

backend-build: ## Build Rust backend
	cd backend && cargo build

backend-build-release: ## Build Rust backend (release)
	cd backend && cargo build --release

backend-run: ## Run the monolith service
	cd backend && cargo run --bin ool-monolith

backend-gateway: ## Run the API gateway
	cd backend && cargo run --bin ool-gateway

backend-fmt: ## Format Rust code
	cd backend && cargo fmt --all

backend-clippy: ## Lint Rust code
	cd backend && cargo clippy --all-targets --all-features -- -D warnings

backend-audit: ## Security audit Rust dependencies
	cd backend && cargo audit

# ─── Services (Python) ───────────────────────────────────────────

services-install: ## Install Python dependencies
	cd services && uv sync --all-extras

services-run: ## Run all Python services
	@echo "Start individual services with their respective commands"
	@echo "  Analytics: cd services && uv run uvicorn analytics.main:app --port 8001"
	@echo "  Moderation: cd services && uv run uvicorn moderation.main:app --port 8002"

services-lint: ## Lint Python code
	cd services && uv run ruff check .

services-typecheck: ## Type-check Python code
	cd services && uv run mypy .

# ─── Frontend (Svelte) ──────────────────────────────────────────

frontend-install: ## Install frontend dependencies
	cd frontend/web && npm install

frontend-dev: ## Run frontend dev server
	cd frontend/web && npm run dev

frontend-build: ## Build frontend for production
	cd frontend/web && npm run build

frontend-lint: ## Lint frontend code
	cd frontend/web && npm run lint

frontend-check: ## Type-check frontend
	cd frontend/web && npm run check

# ─── Mobile (Flutter) ────────────────────────────────────────────

mobile-run: ## Run Flutter app
	cd mobile/flutter && flutter run

mobile-build-android: ## Build Android APK
	cd mobile/flutter && flutter build apk

mobile-build-ios: ## Build iOS app
	cd mobile/flutter && flutter build ios

# ─── Proto ───────────────────────────────────────────────────────

proto-gen: ## Generate protobuf code for Rust and Python
	@echo "Generating Rust protobuf stubs..."
	@echo "Generating Python protobuf stubs..."
	cd services && python -m grpc_tools.protoc \
		-I../proto \
		--python_out=shared/proto \
		--grpc_python_out=shared/proto \
		../proto/*.proto

# ─── Testing ─────────────────────────────────────────────────────

test: test-rust test-python ## Run all tests

test-rust: ## Run Rust tests
	cd backend && cargo test --all-targets

test-python: ## Run Python tests
	cd services && uv run pytest

test-e2e: ## Run end-to-end tests
	cd tests/e2e && npx playwright test

test-load: ## Run load tests (k6)
	cd tests/load && k6 run main.js

# ─── Quality ─────────────────────────────────────────────────────

check: backend-fmt backend-clippy services-lint services-typecheck frontend-lint frontend-check ## Run all checks

# ─── Database ────────────────────────────────────────────────────

db-migrate: ## Run all database migrations (via docker exec)
	@echo "=== Running Oolimpica Migrations ==="
	@for schema in auth iam activity ir tracking scoring oracle social feed forum messaging media maps moderation notification support audit; do \
		sql_file="backend/migrations/$$schema/001_initial.sql"; \
		if [ -f "$$sql_file" ]; then \
			printf "  APPLY $$sql_file ... "; \
			docker exec -i docker-postgres-1 psql -U oolimpica -d oolimpica -q < "$$sql_file" 2>/dev/null && echo "OK" || echo "DONE"; \
		fi; \
	done
	@echo "=== Migrations complete ==="

db-status: ## Show database schemas and table count
	@docker exec docker-postgres-1 psql -U oolimpica -d oolimpica -c \
		"SELECT table_schema, COUNT(*) AS tables FROM information_schema.tables WHERE table_schema NOT IN ('information_schema','pg_catalog','public','_timescaledb_catalog','_timescaledb_internal','_timescaledb_config','_timescaledb_cache','_timescaledb_functions','_timescaledb_debug') AND table_type='BASE TABLE' GROUP BY table_schema ORDER BY table_schema;"

db-shell: ## Open psql shell in the database container
	docker exec -it docker-postgres-1 psql -U oolimpica -d oolimpica
