# ADR-001: Modular Monolith with Phased Microservice Extraction

**Status:** Proposed  
**Date:** 2026-02-06  
**Deciders:** Architecture Team  

## Context

Oolimpica is a startup building a high-load platform targeting 1M concurrent real-time users. The system has complex domain logic (Activity Designer, Live Tracking, Social) that would naturally decompose into many services. However:

1. **Budget is constrained** — a startup cannot afford extensive infrastructure for a full microservice deployment from day one.
2. **Team is small** — operational overhead of managing 15+ microservices with a small team is prohibitive.
3. **Domain boundaries are not yet proven** — premature service extraction often leads to wrong boundaries that are expensive to fix.
4. **Time-to-market** is critical for a startup.

## Decision

We will build the backend as a **Rust modular monolith** with clear module boundaries, internal event bus, and schema-per-module database isolation. Python services (analytics, DSL runtime, moderation, coaching) will run as separate **sidecar processes** connected via gRPC from the start, since they require a different runtime.

The monolith will be designed for **incremental extraction**: each module will communicate only through defined interfaces (traits) and domain events, never through direct database table access across module boundaries.

### Phased Extraction Plan

| Phase | Timeline | Action |
|-------|----------|--------|
| **Phase 1** | Months 1–6 | Modular monolith. All Rust modules in a single binary. Python sidecars via gRPC. |
| **Phase 2** | Months 6–12 | Extract **Live Tracking** and **Real-time Messaging** into separate Rust services (highest connection/throughput requirements). Add NATS for inter-service messaging. |
| **Phase 3** | 12+ months | Extract remaining modules as scaling demands dictate. Introduce service mesh (Linkerd). |

### Module Isolation Rules

1. **Each module owns its database schema.** No cross-schema JOINs in application code.
2. **Modules communicate via trait interfaces** (sync, in-process) and **domain events** (async, via broadcast channel in Phase 1, NATS in Phase 2+).
3. **Shared types** are in `ool-domain` and `ool-events` crates — these contain only data types, no logic.
4. **Python sidecars** communicate with the Rust monolith exclusively via gRPC using protobuf-defined interfaces.
5. **Each module has its own integration test suite** that can run in isolation.

## Consequences

### Positive

- **Low operational overhead** — single deployment unit in Phase 1
- **Fast in-process communication** — no network latency between modules
- **Simple debugging** — single process, standard profiling tools
- **Low infrastructure cost** — fewer containers, simpler orchestration
- **Refactoring safety** — Rust's type system enforces module boundaries at compile time
- **Clear extraction path** — when a module needs independent scaling, its interfaces are already defined

### Negative

- **Scaling is coarse-grained initially** — cannot scale individual modules independently in Phase 1
- **Single point of failure** — monolith crash affects all modules (mitigated by running multiple replicas)
- **Deployment coupling** — a change to any module requires redeploying the entire monolith
- **Resource contention** — CPU-heavy scoring could impact real-time tracking in the same process (mitigated by Tokio task isolation and dedicated thread pools)

### Risks & Mitigations

| Risk | Mitigation |
|------|-----------|
| Module boundaries become tangled | Enforce via Rust crate visibility rules + CI lint checking for cross-module imports |
| Python sidecar latency | gRPC with connection pooling; batch operations where possible |
| Monolith grows too large | Strict module size budgets; trigger extraction when a module exceeds 10K LOC |

## Alternatives Considered

### 1. Microservices from Day One
- **Rejected because:** Operational overhead too high for a startup; domain boundaries not proven; network latency between 15+ services would require complex distributed tracing and transaction management.

### 2. Pure Python Monolith
- **Rejected because:** Cannot meet p95 < 1s latency target under 1M concurrent connections; GIL limits true parallelism; memory overhead per connection too high.

### 3. Serverless / FaaS
- **Rejected because:** Cold start latency incompatible with real-time tracking; WebSocket support is limited/expensive; vendor lock-in; cost unpredictable at scale.

## References

- [Modular Monolith with DDD](https://github.com/kgrzybek/modular-monolith-with-ddd) — Reference architecture
- [MonolithFirst](https://martinfowler.com/bliki/MonolithFirst.html) — Martin Fowler
- [Shopify's Modular Monolith](https://shopify.engineering/deconstructing-monolith-designing-software-maximizes-developer-productivity) — Production reference
