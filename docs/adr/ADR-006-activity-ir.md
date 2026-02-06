# ADR-006: Activity IR as Deterministic Intermediate Representation

**Status:** Proposed  
**Date:** 2026-02-06  
**Deciders:** Architecture Team  
**Origin:** Adopted from legacy architecture's "Activity IR and Designer (three interfaces, one engine)" concept  

## Context

The Activity Designer offers three interfaces: Visual Editor, Creation Wizard, and Starlark DSL. Each produces a different intermediate format:

- **Visual Editor** → a graph model (stages, inputs, constraints, scoring formulas as expression trees)
- **Wizard** → structured answers (key-value pairs describing sport, type, openness, time, sources, etc.)
- **DSL** → a Starlark AST (abstract syntax tree from parsed code)

The system then needs to:
1. **Validate** the activity definition (schema correctness, resource limits, policy compliance)
2. **Store** it (versioned, portable, offline-readable)
3. **Execute** it during live tracking (scoring, state transitions, route evaluation, oracle processing)
4. **Display** it on different clients (web, mobile, support UI)

Without a common representation, each interface would need its own validation logic, execution engine, and storage format — tripling the surface area for bugs and inconsistencies.

The legacy architecture identified this problem and proposed that all interfaces compile to a **single deterministic Activity IR** that the runtime executes.

## Decision

We will introduce an **Activity IR (Intermediate Representation)** as the single canonical format for activity execution. All designer interfaces compile to the IR; all runtime systems (scoring, state machine, route evaluation) execute only the IR.

### IR Design Principles

1. **Deterministic:** Given the same IR and the same event log, the scoring engine always produces the same result. No randomness, no time-dependent behavior except through explicit event timestamps.
2. **Serializable:** The IR is a binary/JSON-serializable format stored in the database and transferable to clients.
3. **Versionable:** Immutable once published. Any modification creates a new IR version (copy-on-write).
4. **Sandboxed:** Scoring functions compiled into the IR execute with strict CPU/memory/time limits.
5. **Portable:** Can be evaluated on the server (for authoritative results) and on the client (for preview/validation during offline design).

### IR Structure

```
ActivityIR
├── metadata
│   ├── version: u32
│   ├── schema_version: u16  (IR format version for forward compat)
│   ├── source_type: Enum(Visual, Wizard, DSL, Mixed)
│   ├── source_hash: SHA256  (of the original source, for auditability)
│   └── compiled_at: DateTime
│
├── definition
│   ├── sport_id: UUID
│   ├── activity_type: Enum(Individual, Group)
│   ├── openness: Enum(Open, Closed, Limited)
│   ├── locality: Enum(Local, Global)
│   ├── time_constraint: TimeConstraintIR
│   ├── roles: Vec<RoleIR>
│   ├── data_sources: Vec<DataSourceIR>
│   ├── membership_rules: Option<MembershipRuleIR>
│   └── settings: Map<String, SettingValue>
│
├── scoring
│   ├── parameters: Vec<ScoreParameterIR>
│   ├── bytecode: Vec<Instruction>  ← compiled scoring logic
│   ├── rank_order: Enum(Asc, Desc)
│   ├── tiebreaker: Option<TiebreakerIR>
│   └── aggregations: Vec<AggregationIR>
│
├── state_machine
│   ├── states: Vec<StateIR>
│   ├── transitions: Vec<TransitionIR>
│   │   ├── from: StateIR
│   │   ├── to: StateIR
│   │   ├── trigger: TriggerIR  (manual, timed, condition-based)
│   │   └── condition: Option<Vec<Instruction>>  ← compiled condition
│   └── terminal_states: Vec<StateIR>
│
├── validation_rules
│   ├── geofence: Option<GeofenceIR>  (serialized geometry)
│   ├── route: Option<RouteIR>  (serialized linestring + tolerance)
│   ├── checkpoints: Vec<CheckpointIR>
│   ├── source_acceptance: Vec<SourceRuleIR>
│   └── oracle_schemas: Vec<OracleSchemaIR>
│
└── map_config
    ├── base_layer: Enum(OSM, Satellite, Terrain)
    ├── route_geometry: Option<GeoJSON>
    ├── geofence_geometry: Option<GeoJSON>
    └── route_tolerance_meters: Option<f64>
```

### Scoring Bytecode

The scoring section contains compiled bytecode rather than source code. This ensures:
- **Determinism:** no parser differences between server and client
- **Performance:** bytecode evaluation is faster than AST interpretation
- **Safety:** bytecode instruction set is limited (no I/O, no unbounded loops)

The instruction set is a simple stack machine:

```
Instruction Set:
  PUSH_CONST(f64)       — push a constant
  PUSH_PARAM(name)      — push a scoring parameter from the event
  PUSH_EVENT_FIELD(path)— push a field from the current event
  ADD, SUB, MUL, DIV    — arithmetic
  MIN, MAX, AVG, SUM    — aggregation over event sequences
  CMP_LT, CMP_GT, CMP_EQ — comparison
  IF_ELSE               — conditional
  FILTER(condition)     — filter events by condition
  COUNT                 — count filtered events
  DURATION              — compute duration between timestamps
  DISTANCE              — compute distance between geopoints
  RETURN                — return the top of stack as the score
```

Example: "distance × style_average / elapsed_time" compiles to:

```
FILTER(source_role == "pillow_tracker")
PUSH_EVENT_FIELD("distance_m")
SUM
FILTER(source_role == "judge")
PUSH_EVENT_FIELD("style_score")
AVG
MUL
PUSH_PARAM("elapsed_seconds")
DIV
RETURN
```

### Compilation Pipeline

```
Visual Editor Graph ─┐
                     │     ┌──────────────────────┐
Wizard Answers ──────┼────►│  IR Compiler (ool-ir)  │
                     │     │                        │
Starlark AST ────────┘     │  1. Normalize input    │
                           │  2. Resolve references  │
                           │  3. Compile scoring to  │
                           │     bytecode            │
                           │  4. Compile conditions  │
                           │     to bytecode         │
                           │  5. Serialize geometry   │
                           │  6. Validate (schema,   │
                           │     resources, policy)  │
                           │  7. Compute source hash │
                           └──────────┬─────────────┘
                                      │
                                      ▼
                           ┌──────────────────────┐
                           │  Validated ActivityIR  │
                           │  (stored, versioned,   │
                           │   deterministic)        │
                           └──────────────────────┘
```

### Validation Pipeline

The IR compiler runs a multi-stage validation before producing a valid IR:

| Stage | Checks | Example |
|-------|--------|---------|
| **Schema validation** | Required fields present, types correct, enums valid | Activity must have at least one role |
| **Static analysis** | Scoring bytecode is valid; no infinite loops; stack is balanced | Bytecode terminates within bounded steps |
| **Resource limits** | Bytecode length < 10K instructions; geometry < 100MB | Prevents resource exhaustion |
| **Policy checks** | Source/locality/time constraints are consistent | Cannot have a "local" activity without geofence |
| **Referential integrity** | All referenced roles exist; oracle schemas match data sources | Judge role referenced in scoring must be defined in roles |

### Runtime Execution

The scoring engine executes the IR deterministically over the event log:

```
Event Log (NATS JetStream)
    │
    ▼
┌────────────────────────────────────────────┐
│           IR Runtime (ool-scoring)           │
│                                             │
│  1. Load Activity IR from cache/DB          │
│  2. Replay event log from last checkpoint   │
│  3. For each event:                         │
│     a. Validate against source_acceptance   │
│     b. Execute scoring bytecode             │
│     c. Update accumulated scores            │
│     d. Check state transition conditions    │
│  4. Emit score updates to NATS              │
│  5. Checkpoint position in event log        │
│                                             │
│  Determinism guarantee:                     │
│  same IR + same events = same scores        │
│  (verifiable by replaying from scratch)     │
└────────────────────────────────────────────┘
```

## Consequences

### Positive

- **Single source of truth** — one format for validation, storage, and execution
- **Deterministic results** — event log replay always produces the same scores (critical for disputes)
- **Offline consistency** — the same IR can be previewed on mobile and executed on the server
- **Performance** — bytecode evaluation is fast; no parsing at runtime
- **Auditability** — IR is versioned and immutable; source hash links back to the original input
- **Forward compatibility** — IR schema_version allows evolving the format without breaking existing activities
- **Simpler runtime** — scoring engine only needs to understand bytecode, not three different input formats

### Negative

- **Compilation complexity** — three frontends (visual, wizard, DSL) each need a compiler targeting the same IR
- **Bytecode debugging** — harder to debug scoring issues than with interpreted source code (mitigated by source maps and a decompiler)
- **IR format maintenance** — the instruction set must be extended carefully to maintain backward compatibility
- **Two representations** — the human-readable source and the compiled IR must be kept in sync

### Risks & Mitigations

| Risk | Mitigation |
|------|-----------|
| IR format needs breaking changes | Schema versioning (schema_version field); migration tool to recompile old IRs |
| Scoring bytecode has a bug | Source hash allows recompilation from original; event log replay allows re-scoring |
| IR is too large for mobile | Compress with zstd; lazy-load map geometry; separate metadata from geometry |
| Three compilers diverge in behavior | Comprehensive IR round-trip tests: compile from each frontend, verify identical IR |

## Alternatives Considered

### 1. Execute source formats directly (no IR)
- **Rejected because:** Three separate execution engines (graph interpreter, wizard evaluator, Starlark runtime) would triple the surface area for bugs and make determinism guarantees very hard to maintain.

### 2. JSON as the IR format (no bytecode)
- **Pros:** Human-readable, easy to debug
- **Rejected because:** JSON scoring expressions would need to be parsed and interpreted at runtime; slower than bytecode; harder to validate statically; no bounded execution guarantee.

### 3. WASM as the IR format
- **Pros:** Industry standard, portable, sandboxed
- **Rejected because:** Overkill for this domain; WASM toolchain is complex; scoring functions are simple enough for a custom stack machine; WASM debugging is harder.

## References

- Legacy architecture: "Activity IR and Designer (three interfaces, one engine)" section
- [Smart Contract Design Patterns](https://ethereum.org/en/developers/docs/smart-contracts/) — analogous deterministic execution model
- [eBPF Instruction Set](https://www.kernel.org/doc/html/latest/bpf/instruction-set.html) — reference for safe, bounded bytecode design
- [WebAssembly Design Rationale](https://webassembly.org/docs/rationale/) — prior art for portable deterministic bytecode
