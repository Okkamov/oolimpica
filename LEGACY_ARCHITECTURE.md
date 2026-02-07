# Open Olimpica — High-Level Architecture (v1 merged)

Consolidated architecture with a clear control-plane vs realtime/data-plane split, deterministic Activity IR at the core, and formal offline-first sync. Built to start cost-efficiently and scale to 1M realtime users.

---

### Goals & key constraints
- **Killer modes**: **Live Tracking** (p95 < 1s) and **Activity Designer** (offline-capable).
- **Tracking sources**: smartphone + track-file upload first; other sensors/telemetry via plugins; Activities define allowed sources and Oracles.
- **Offline required**: tracking and designer edits must work offline and sync safely.
- **High-load**: up to **1M realtime users** with startup-friendly footprint.
- **Stack**: **Rust + Python** backend, **Vue 3 (Nuxt 3)** web, **Flutter** mobile, **PostgreSQL (+ PostGIS/Timescale)**, **Redis**, **NATS JetStream** (Kafka later), **S3-compatible object storage**.
- **AuthN/MFA**: email + password + **TOTP** minimum.

---

### Logical architecture (control plane vs realtime/data plane)
```mermaid
flowchart LR
  subgraph Clients
    Web[Vue 3 Web/PWA]
    Mobile[Flutter]
  end

  subgraph Edge
    CDN[CDN + WAF]
    APIGW[API GW\nHTTP/gRPC]
    RTGW[Realtime GW (Rust)\nWS/QUIC]
  end

  subgraph ControlPlane
    AUTH[AuthN/MFA\n(Rust)]
    IAM[Policy Engine\n(ABAC)]
    ACT[Activity Service\nTemplates/Instances]
    DES[Designer Service\n(IR build/validate)]
    ORA[Oracle Router]
    SOC[Social/Feed/Media]
    MOD[Moderation & Support]
    INT[Integrations\n(Strava import)]
  end

  subgraph RealtimePlane
    TRK[Tracking Ingest\n(Rust)]
    MSG[Messaging/Presence]
    SCORE[Scoring/Rules Exec\n(det IR)]
  end

  subgraph DataPlane
    PG[(PostgreSQL\n+ PostGIS)]
    TS[(Timescale/Partitioned TS)]
    OBJ[(Object Storage)]
    REDIS[(Redis)]
    BUS[(NATS JetStream\n→ Kafka later)]
    LOG[(Audit/Event Log)]
  end

  Web --> CDN --> APIGW
  Mobile --> CDN --> APIGW
  Web --> RTGW
  Mobile --> RTGW

  APIGW --> AUTH
  APIGW --> ACT
  APIGW --> SOC
  APIGW --> MOD
  APIGW --> INT
  APIGW --> DES
  APIGW --> IAM

  RTGW --> TRK
  RTGW --> MSG

  TRK --> BUS
  BUS --> SCORE
  BUS --> ORA
  BUS --> MSG

  SCORE --> PG
  ACT --> PG
  DES --> PG
  SOC --> PG
  SOC --> OBJ
  TRK --> TS
  TRK --> PG
  MSG <--> REDIS
  BUS --> LOG
```

---

### Domain model
- **Identity/User**: credentials, MFA, devices, sessions.
- **Groups & Communities**:
  - Community (individuals), peer group (individuals only), multi-level group (individuals, communities, groups).
  - Enforce acyclic graph; depth soft cap 16, hard cap 255 at write-time.
- **Activity (smart-contract-like)**:
  - **ActivityTemplate**: preset/custom + designer state + DSL.
  - **ActivityInstance**: execution with participant roles (protocol-only).
  - **Rules/Scoring**: deterministic over event log.
  - **Sources**: trackers/files/sensors/telemetry; Oracle policies; locality (geofence/route); time window (bounded/unbounded).
- **Tracking**: track points, sensor streams, equipment telemetry, file imports.
- **Social**: activity publications, feeds, forums, media, messaging.
- **Moderation/Support**: cases, escalation L1→L2→L3, optional MCP moderation.

---

### Activity IR and Designer (three interfaces, one engine)
- Interfaces: **Wizard**, **Visual**, **DSL** (Starlark recommended; Lua optional).
- All compile to **Activity IR** (deterministic). Execution/scoring runs IR only.
- Validation pipeline: schema + static checks (resource/time limits) + policy checks (sources/locality/time window).
- Route-aware: PostGIS for routes, snapping/tolerance to evaluate track accuracy.

---

### Offline-first & sync model
- **Tracking offline**: local store (SQLite mobile, IndexedDB PWA); sync as append-only events with idempotency keys; server dedupe by deterministic ordering (device time + server receipt).
- **Designer offline**: versioned document; diff/patch sync; deterministic merge (MVP LWW, CRDT later); produces IR.
- **Event-first ingest**: tracking, designer edits, oracle messages, moderation events are append-only streams.

---

### Data & storage
- **PostgreSQL** as source of truth; **PostGIS** for geospatial; **TimescaleDB/partitioning** for time-series.
- **Redis**: presence, ephemeral room state, hot caches (membership, activity summaries, feeds).
- **Object storage**: media and track uploads (GPX/FIT/TCX).
- **Message bus**: **NATS JetStream** initially; Kafka later if domains require higher ordering/throughput guarantees.
- **Audit/Event log**: append-only for security, moderation, and support traceability.
- **Group hierarchy storage**: closure table or materialized path; enforce depth/acyclicity at write-time.

---

### Realtime and ingest (p95 < 1s)
- **RT Gateway (Rust)**: terminates WS/QUIC; authenticates; per-user/device/activity rate limits; applies backpressure before bus saturation.
- **Sharding**: by **activity_id** (and optionally region) to isolate hot activities.
- **Consistency**: realtime views are eventual; authoritative scores from deterministic scoring over event log.

---

### AuthN/AuthZ and security
- **AuthN**: email + password + **TOTP**; device binding; short-lived access tokens + refresh; anomaly hooks.
- **Policy Engine (ABAC)**: scenario-based rules; Activity roles are protocol-only (no system privileges).
- **Auditing**: privileged actions and moderation decisions appended to LOG.

---

### Oracles, plugins, integrations
- **Oracle Router**: signed user-oracle events and external webhooks (weather/timing) normalized to typed events on the bus; future judge-signed protocols reuse this path.
- **Plugin framework**: server-side adapters for sources (file parsers, vendors, device telemetry) and oracle feeds; sandboxed where needed.
- **Strava**: import-only for MVP; Zwift deferred.

---

### Moderation & support
- **L1**: community/group moderation; optional paid MCP moderation per community.
- **L2**: global moderation for complaints and onboarding first-N messages.
- **L3**: technical support UI with broad authority and full audit trails.
- **Connectors**: MCP moderation engines via bus; decisions applied by MOD service under policy.

---

### Scalability path (cost-aware → global)
- **Phase 1 (MVP)**: single region, modular monolith deployment; split Realtime Gateway/Tracking Ingest into Rust services; PostgreSQL + Redis + NATS + object storage.
- **Phase 2**: shard realtime by activity/region; add read replicas; partition time-series.
- **Phase 3**: selective service extraction (Social/Media, Analytics); introduce Kafka if needed; regional realtime edges with centralized control-plane writes until multi-region consistency is required.

---

### MVP slice (build order)
1) Auth + MFA; baseline ABAC policies.  
2) Activity Designer (wizard + visual) → IR; validation; preset library.  
3) Live Tracking: phone + file upload; offline capture/sync; route support (PostGIS).  
4) Scoring over event log; basic leaderboards.  
5) Groups/communities (depth enforcement), posting activity results to feeds.  
6) Moderation L1/L2 basics; audit log; MCP connector stub.  

---

### Goals & key constraints (architecture drivers)
- **Two killer modes**: **Live Tracking** (p95 < 1s) and **Activity Designer** (must work **offline**).
- **Primary tracking sources**: smartphone tracking + track-file upload (GPX/FIT/TCX). Other sources are connected via **plugins**.
- **Activity-defined sources**: each Activity specifies acceptable sources (track, sensors, telemetry), plus Oracles.
- **High-load**: up to **1M real-time users**; cost-sensitive early stage; must scale flexibly.
- **Tech stack**: **Rust + Python** backend, **Vue 3 (Nuxt 3)** frontend, mobile via **Flutter** (recommended), **PostgreSQL (+ extensions)** initially with a migration path to other DBMS later.
- **AuthN/MFA minimum**: email + password + **TOTP**.
- **Offline mode required**: Live Tracking must continue recording locally; Activity Designer must fully function offline with sync.

---

### High-level architecture (start cost-efficient, scale to global)
**Recommendation**: start as a **modular monolith** (single deployable with strict internal module boundaries), then evolve to services as load/team demands. This minimizes early operational cost while preserving a clean migration path.

#### Core components (logical, regardless of deployment shape)
```mermaid
flowchart LR
  subgraph Clients
    Web[Vue 3 Web/PWA]
    Mobile[Flutter Mobile]
  end

  subgraph Edge
    CDN[CDN + WAF]
    APIGW[API Gateway\nHTTP + WS]
    RTGW[Realtime Gateway (Rust)\nWS/QUIC]
  end

  subgraph Backend
    AUTH[Auth & MFA\n(Rust)]
    ACT[Activity Service\nTemplates/Instances]
    DES[Designer/DSL Service\n(Starlark/Lua)]
    TRK[Tracking Ingest\n(Rust)]
    SCORE[Scoring/Rules Engine\nDeterministic]
    SOC[Social: feed/posts/media/forums]
    MSG[Messaging/Presence]
    ORA[Oracle Router\n(user/external)]
    MOD[Moderation + Support\nworkflows + MCP connectors]
    INT[Integrations\n(Strava import)]
    ANA[Analytics (Python)\nbatch + near-real-time]
  end

  subgraph Data
    PG[(PostgreSQL)]
    TS[(Time-series ext\n(TimescaleDB))]
    GEO[(PostGIS)]
    OBJ[(Object Storage\nS3-compatible)]
    REDIS[(Redis\ncache/presence)]
    BUS[(NATS JetStream\nor Kafka later)]
  end

  Web --> CDN --> APIGW
  Mobile --> CDN --> APIGW
  Web --> RTGW
  Mobile --> RTGW

  APIGW --> AUTH
  APIGW --> ACT
  APIGW --> SOC
  APIGW --> INT
  RTGW --> TRK
  TRK --> BUS
  BUS --> SCORE
  BUS --> MSG
  BUS --> ORA
  SCORE --> PG
  ACT --> PG
  DES --> PG
  SOC --> PG
  SOC --> OBJ
  TRK --> TS
  TRK --> GEO
  MSG <--> REDIS
  ANA --> PG
```

---

### Domain model (what the system is built around)
- **Identity/User**: credentials, MFA, devices, sessions.
- **Groups & Communities**:
  - **Community**: contains individuals.
  - **Peer-to-peer group**: cannot include communities (individuals only).
  - **Multi-level group**: can include individuals, communities, and other groups.
  - **No cycles** (guaranteed); depth supported up to 255; best to keep typical nesting ≤ 16.
- **Activity (smart-contract-like)**:
  - **ActivityTemplate**: preset/custom definition + designer state + DSL.
  - **ActivityInstance**: execution/run with participants and protocol roles.
  - **Rules/Scoring**: deterministic evaluation from events.
  - **Accepted sources**: trackers/files/sensors/telemetry and Oracle policies.
  - **Locality**: geofence/region + optional route track.
  - **Time window**: bounded (fixed interval) or unlimited.
- **Tracking**: track points, sensor streams, equipment telemetry, file imports.
- **Social**: publications from activities, feeds, forums, media, messaging.
- **Moderation/Support**: cases and escalation (L1→L2→L3), optional MCP moderation.

---

### Data & storage strategy (PostgreSQL-first, scalable path)
- **PostgreSQL** as the system of record.
- Extensions:
  - **PostGIS**: routes, geofences, locality constraints and spatial queries.
  - **TimescaleDB** (or native partitioning): high-ingest time-series for tracking streams.
- **Object storage**: media (photos/videos) and uploaded track files. Start with S3-compatible (e.g., MinIO) and migrate later if needed.
- **Redis**:
  - presence, typing indicators, ephemeral chat state
  - caches (activity metadata, membership snapshots, feed hot keys)
- **Group hierarchy** (acyclic, depth limit):
  - Start with **closure table** or **materialized path**.
  - Enforce acyclicity and depth at write-time.

---

### Realtime subsystem (p95 < 1s)
- **Rust Realtime Gateway**: WebSocket first (web/mobile friendly), QUIC optional later.
- **Message bus**: **NATS JetStream** recommended initially (lower ops overhead than Kafka). Kafka later if required.
- **Sharding**: shard by **activity_id** (and optionally region) so each realtime node handles a subset of activities.
- **Backpressure & rate limiting**: per device/user/activity to protect ingest under spikes.
- **Consistency model**:
  - realtime updates are **eventual** (fast)
  - authoritative results are computed by the **scoring engine** from the event log

---

### Offline-first design (Designer + Live Tracking)

#### Live Tracking offline
- Record locally (mobile: SQLite; web/PWA: IndexedDB).
- Sync as **append-only events** with idempotency keys.
- Server dedupes and merges using deterministic ordering rules (device timestamp + server receipt).

#### Activity Designer offline (hard requirement)
- Treat designer state as a **versioned document**:
  - store locally
  - sync using diff/patch events
  - conflict resolution: MVP can use deterministic last-writer-wins; evolve to CRDT if collaborative editing becomes realtime
- Designer outputs:
  - **Graph model** (visual designer)
  - **Wizard answers** (structured)
  - **DSL script** (Starlark/Lua)
  - compiled into a single deterministic **Activity IR**

---

### Activity Designer: 3 interfaces, one engine
- **Visual Designer**: edits an Activity graph (stages, inputs, constraints, scoring).
- **Wizard**: generates the same graph through guided questions; then opens Visual for final edits.
- **DSL**:
  - **Starlark** is recommended (deterministic, sandboxable, good Rust support).
  - DSL compiles to **Activity IR** with strict validation and resource limits (time/memory/opcount).

**Key principle**: execution and scoring run **only Activity IR**, never UI objects. This keeps mobile/web/offline consistent and makes Activities “contract-like”.

---

### Oracles, plugins, and integrations
- **Oracle Router**: a single mechanism for:
  - user-oracles (e.g., judge-like accounts sending structured events)
  - external services (weather/timekeeping/etc.) connected via API
  - future “judge-signed protocol” (later phase)
- **Plugin framework** (initially server-side):
  - source adapters: file parsers, vendors, device telemetry sources
  - oracle adapters: webhook ingest + schema validation + policy enforcement
- **Strava**: import only (as required). Zwift postponed.

---

### Authentication, MFA, and scenario-based rights
- **AuthN minimum**: email + password + **TOTP**.
- **Sessions**: short-lived access tokens + refresh; device binding; auditing hooks.
- **Authorization model**:
  - system roles: Individual, Owner, Moderator, Oracle, Support Specialist
  - scenario-based policies (ABAC-style): action + resource + context (community policy, activity policy, moderation policy)
- **Important separation**: “roles inside an Activity protocol” do **not** grant system privileges.

---

### Moderation & multi-level support (including MCP)
- **Level 1**: group/community moderation; scoped by community policy and paid MCP moderation options.
- **Level 2**: global moderation for complaints and typical situations (conflict resolution, inappropriate content).
- **Level 3**: technical support with broad authority; dedicated UI + audit trails.
- **MCP moderation connectors**: external moderation engines receive content/events and return decisions/actions; always policy-scoped per community.

---

### Scalability path (startup-friendly → global)
- Start: single region, modular monolith, PostgreSQL + Redis + NATS + object storage.
- Scale stepwise:
  - split out **Realtime Gateway / Tracking Ingest** first (Rust)
  - then **Social/Media**, then **Analytics**
  - add regional realtime edges; keep authoritative writes centralized until needed
  - partition tracking time-series; add read replicas; later consider multi-region read models for feeds

---

### Suggested next deliverables (Step 2)
- **C4 architecture pack**: Context, Container, Component diagrams.
- **MVP scope** focused on:
  - Live Tracking (phone + file upload), basic scoring, presets
  - Offline Designer (wizard + visual; DSL scaffolded early)
  - Basic groups/communities + posting activity results into feeds
  - Auth + MFA + minimum moderation/support workflows

