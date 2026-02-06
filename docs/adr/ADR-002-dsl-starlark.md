# ADR-002: Starlark as Activity Designer DSL

**Status:** Proposed  
**Date:** 2026-02-06  
**Deciders:** Architecture Team  

## Context

The Activity Designer is Oolimpica's killer feature — it allows users to define arbitrary competition formats and rules programmatically. The system requires a Domain-Specific Language (DSL) that enables:

1. **Complex scoring logic** — custom formulas beyond what a visual builder can express
2. **Multi-stage competitions** — qualifications, group stages, finals with elimination
3. **Custom oracle message processing** — defining how external data affects scoring
4. **Conditional state transitions** — rules for when activities change state
5. **Extensible settings** — participation fees, eligibility checks, equipment rules

The DSL must be:
- **Safe to execute** — user-provided code running on our servers must be sandboxed
- **Deterministic** — same inputs must always produce the same outputs (smart-contract-like)
- **Approachable** — many users are amateurs, not developers
- **Performant** — scoring functions may be called millions of times during a live activity
- **Offline-capable** — must execute on mobile devices (or at least be parseable/validatable)

## Decision

We will use **Starlark** as the Activity DSL.

Starlark is a dialect of Python designed by Google for the Bazel build system. It is:
- **Syntactically Python** — familiar to a huge developer population
- **Sandboxed by design** — no filesystem access, no network, no imports of arbitrary modules
- **Deterministic** — no `hash()` randomization, no threads, guaranteed termination (no `while` loops)
- **Embeddable** — `starlark-rust` crate provides a native Rust evaluator with CPU/memory limits

### Implementation Architecture

```
┌──────────────────────────────────────────────────┐
│              DSL Execution Stack                   │
│                                                    │
│  User Starlark Code                                │
│       │                                            │
│       ▼                                            │
│  ┌──────────────────┐                              │
│  │  Starlark Parser  │ (syntax validation)          │
│  └────────┬─────────┘                              │
│           ▼                                        │
│  ┌──────────────────┐                              │
│  │  Oolimpica StdLib │ (Activity, Scoring, Route...) │
│  └────────┬─────────┘                              │
│           ▼                                        │
│  ┌──────────────────┐                              │
│  │  Sandbox Runtime  │                              │
│  │  - CPU limit: 5s  │                              │
│  │  - Mem limit: 64MB│                              │
│  │  - No I/O          │                              │
│  └────────┬─────────┘                              │
│           ▼                                        │
│  ┌──────────────────┐                              │
│  │  Validated Output │ (ActivityDefinition JSON)    │
│  └──────────────────┘                              │
└──────────────────────────────────────────────────┘
```

### Standard Library (Oolimpica-specific)

The DSL includes a rich standard library of domain types:

| Module | Types / Functions |
|--------|------------------|
| `activity` | `Activity`, `ActivityType`, `Openness`, `Locality` |
| `scoring` | `ScoringRule`, `ScoreParameter`, `RankOrder`, `Tiebreaker` |
| `time` | `TimeInterval`, `Duration`, `Schedule`, `Recurring` |
| `geo` | `Geofence`, `Route`, `GeoPoint`, `Region` |
| `oracle` | `OracleConfig`, `MessageSchema`, `DataSource` |
| `roles` | `RoleDefinition`, `MembershipRule` |
| `settings` | `Money`, `AgeRange`, `Equipment`, `CustomField` |
| `math` | `sum`, `avg`, `min`, `max`, `median`, `std_dev` |

### Execution Contexts

| Context | Runtime | Notes |
|---------|---------|-------|
| **Activity Definition** | Backend (starlark-rust) | When user saves/publishes an activity |
| **Live Scoring** | Backend (starlark-rust) | Scoring function called per tracking event |
| **Validation** | Backend (starlark-rust) | Pre-flight validation during wizard/editor |
| **Offline Preview** | Client (WASM or Python) | Syntax check and preview on device |

### Rust Integration

```rust
use starlark::environment::{GlobalsBuilder, Module};
use starlark::eval::Evaluator;
use starlark::syntax::{AstModule, Dialect};
use starlark::values::Value;

fn execute_activity_dsl(code: &str) -> Result<ActivityDefinition, DslError> {
    let ast = AstModule::parse("activity.star", code.to_owned(), &STARLARK_DIALECT)?;

    let globals = GlobalsBuilder::extended()
        .with(oolimpica_stdlib)   // Register our standard library
        .build();

    let module = Module::new();
    let mut eval = Evaluator::new(&module);

    // Safety limits
    eval.set_max_callstack_size(100)?;
    // CPU limiting via tokio::time::timeout wrapping

    let _result = eval.eval_module(ast, &globals)?;

    // Extract the ActivityDefinition from the module
    let activity = module.get("activity")
        .ok_or(DslError::NoActivityDefined)?;

    activity.try_into_activity_definition()
}
```

## Consequences

### Positive

- **Python-like syntax** — approachable for non-expert programmers
- **Inherently sandboxed** — no security risk from user code execution
- **Deterministic** — scoring results are reproducible
- **High-performance Rust evaluator** — `starlark-rust` is production-proven (used in Meta's Buck2)
- **No `while` loops** — guaranteed termination (only `for` loops over finite iterables)
- **Rich ecosystem** — good documentation, active maintenance by Meta

### Negative

- **Not a "real" language** — advanced users may want full Python/JS capabilities
- **Limited standard library** — we must build the entire domain stdlib ourselves
- **No async** — cannot call external APIs from within DSL (by design, but limits flexibility)
- **Learning curve** — despite Python similarity, Starlark has notable differences (no classes, immutable by default)
- **WASM compilation** — `starlark-rust` compiled to WASM for offline client-side execution adds complexity

### Risks & Mitigations

| Risk | Mitigation |
|------|-----------|
| Users find Starlark too limiting | Tier 1 (visual) and Tier 2 (wizard) interfaces cover 95% of use cases; DSL is for power users |
| Scoring function is too slow | Benchmark on typical activities; optimize hot paths; pre-compile scoring functions |
| DSL backward compatibility breaks | Version DSL stdlib; activity definitions pin a stdlib version |

## Alternatives Considered

### 1. Lua
- **Pros:** Lightweight, embeddable, well-known in gaming
- **Rejected because:** Not sandboxed by default (requires custom sandbox), mutable state makes determinism harder to guarantee, less familiar syntax than Python

### 2. Custom DSL (parser combinator)
- **Pros:** Fully controlled syntax, minimal runtime
- **Rejected because:** Enormous development effort; no ecosystem; maintenance burden; users must learn a completely new language

### 3. JavaScript (V8 isolates / QuickJS)
- **Pros:** Most widely known language, rich ecosystem
- **Rejected because:** Not deterministic (Date, Math.random, microtask ordering); sandboxing is complex; V8 isolates are heavy; QuickJS is slow

### 4. WASM-based DSL
- **Pros:** Language-agnostic, sandboxed
- **Rejected because:** Too low-level for end users; compilation toolchain complexity; poor debugging experience

### 5. JSON/YAML Configuration (no code)
- **Pros:** Simple, no execution risk
- **Rejected because:** Cannot express complex scoring logic, multi-stage competitions, or conditional rules

## References

- [Starlark Language Spec](https://github.com/bazelbuild/starlark/blob/master/spec.md)
- [starlark-rust](https://github.com/facebook/starlark-rust) — Meta's Rust implementation
- [Buck2 Build System](https://buck2.build/) — Production use of starlark-rust at scale
