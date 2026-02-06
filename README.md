# Oolimpica

**A global, high-load web service that automates competitions for amateur athletes across any sport.**

Oolimpica empowers amateur athletes to define, run, and track their own competitions through an innovative **Activity Designer** — a system where activities function like smart contracts: designed, published, executed, and producing verifiable results.

## Key Features

- **Activity Designer** — Three-tier creation system (visual editor, step-by-step wizard, Starlark DSL) for any conceivable competition format
- **Live Tracking** — Real-time activity recording with sub-second updates (p95 < 1s) from smartphones, file uploads, sensors, and oracles
- **Social Platform** — Hierarchical communities and groups (up to 16 levels) with feeds, forums, and messaging
- **Analytics** — Comprehensive post-activity analysis with cross-activity comparison
- **Coach/AI Integration** — Pluggable coaching via built-in advisor, third-party plugins, MCP AI, or human experts
- **Offline-First** — Full offline support for Activity Designer and Live Tracking

## Architecture

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the complete high-level architecture, [docs/IMPLEMENTATION_PLAN.md](docs/IMPLEMENTATION_PLAN.md) for the human team build plan, and [docs/AGENT_WORKPLAN.md](docs/AGENT_WORKPLAN.md) for the LLM agent orchestration plan. Key topics include:
- Domain model and Activity lifecycle
- Service architecture (modular monolith with phased microservice extraction)
- Real-time pipeline (WebSocket + NATS)
- Data architecture (PostgreSQL + PostGIS + TimescaleDB)
- Offline sync protocol
- Security and moderation systems

### Architecture Decision Records

| ADR | Decision |
|-----|----------|
| [ADR-001](docs/adr/ADR-001-modular-monolith.md) | Modular Monolith with phased extraction |
| [ADR-002](docs/adr/ADR-002-dsl-starlark.md) | Starlark as Activity Designer DSL |
| [ADR-003](docs/adr/ADR-003-realtime-architecture.md) | WebSocket + NATS for real-time |
| [ADR-004](docs/adr/ADR-004-offline-first.md) | Offline-first with CRDT sync |

## Technology Stack

| Layer | Technologies |
|-------|-------------|
| **Backend (Core)** | Rust (tokio, axum), PostgreSQL 16 + PostGIS + TimescaleDB, Redis 7, NATS |
| **Backend (Services)** | Python (FastAPI), Starlark DSL, gRPC |
| **Frontend (Web)** | SvelteKit 5 (PWA), MapLibre GL JS |
| **Frontend (Mobile)** | Flutter, flutter_map |
| **Infrastructure** | Docker, Kubernetes (k3s), Terraform |
| **Search** | Meilisearch |
| **Object Storage** | MinIO (S3-compatible) |
| **Observability** | Prometheus, Grafana, Loki, Jaeger |

## Project Structure

```
oolimpica/
├── docs/              # Architecture docs, ADRs, diagrams
├── backend/           # Rust workspace (gateway + modular monolith)
│   ├── gateway/       # API gateway (WebSocket, routing, auth)
│   ├── monolith/      # Core services binary
│   ├── modules/       # Feature modules (14 crates)
│   ├── shared/        # Shared libraries (domain, events, db, common)
│   └── migrations/    # SQL migrations per schema
├── services/          # Python services (analytics, DSL, moderation, coach)
├── proto/             # Protobuf/gRPC definitions
├── dsl/               # Starlark DSL stdlib, presets, examples
├── frontend/          # SvelteKit web app + support dashboard
├── mobile/            # Flutter mobile app
├── infra/             # Docker, Kubernetes, Terraform
└── tests/             # Integration, E2E, load tests
```

## Getting Started

### Prerequisites

- Rust 1.84+ (install via [rustup](https://rustup.rs/))
- Python 3.12+ with [uv](https://docs.astral.sh/uv/)
- Node.js 22+ with npm
- Docker and Docker Compose
- Flutter SDK (for mobile development)

### Local Development

```bash
# Start infrastructure services
make infra-up

# Run the Rust backend
make backend-run

# Run Python services
make services-run

# Run the web frontend
make frontend-dev

# Run all checks
make check
```

### Running Tests

```bash
make test          # All tests
make test-rust     # Rust unit + integration tests
make test-python   # Python tests
make test-e2e      # End-to-end tests
make test-load     # Load tests (k6)
```

## License

AGPL-3.0 — See [LICENSE](LICENSE) for details.
