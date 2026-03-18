# Oolimpica — High-Level Architecture

> **Version:** 0.1.0-draft  
> **Date:** 2026-02-06  
> **Status:** Proposal  

---

## Table of Contents

1. [Executive Summary](#1-executive-summary)
2. [System Context](#2-system-context)
3. [Guiding Principles](#3-guiding-principles)
4. [Domain Model](#4-domain-model)
5. [Functional Architecture (Modes)](#5-functional-architecture-modes)
6. [Service Architecture](#6-service-architecture)
7. [Activity Designer — Deep Dive](#7-activity-designer--deep-dive)
8. [Live Tracking — Deep Dive](#8-live-tracking--deep-dive)
9. [Real-Time Architecture](#9-real-time-architecture)
10. [Data Architecture](#10-data-architecture)
11. [Offline Architecture](#11-offline-architecture)
12. [Security & Authentication](#12-security--authentication)
13. [Moderation Architecture](#13-moderation-architecture)
14. [Integration Architecture](#14-integration-architecture)
15. [Social & Group Hierarchy](#15-social--group-hierarchy)
16. [Support System](#16-support-system)
17. [Infrastructure & Deployment](#17-infrastructure--deployment)
18. [Scalability Strategy](#18-scalability-strategy)
19. [Technology Stack Summary](#19-technology-stack-summary)
20. [Project Structure](#20-project-structure)
21. [MVP Build Order](#21-mvp-build-order)
22. [Key ADRs](#22-key-adrs)

---

## 1. Executive Summary

**Oolimpica** is a global, high-load web service that automates competitions held by amateur athletes across any sport. The platform's defining feature is the **Activity Designer** — a system that allows amateurs themselves to define formats and rules of competitions, functioning similarly to a smart contract: an Activity is designed, published, executed, and ultimately produces a verifiable result.

The system must support **1 million concurrent real-time users** with a **p95 update latency under 1 second**, operate on a startup-friendly budget, and provide full offline capability for both activity design and live tracking.

### Core Value Propositions

| Feature | Description |
|---|---|
| **Activity Designer** | Three-tier creation system (visual editor, wizard, DSL) for any conceivable competition |
| **Live Tracking** | Real-time activity recording with sub-second updates from smartphones, file uploads, sensors, and oracles |
| **Social Platform** | Hierarchical communities and groups (up to 16 levels) with feeds, forums, and messaging |
| **Coach/AI Integration** | Pluggable coaching via built-in advisor, third-party plugins, MCP-based AI, or human experts |
| **Analytics** | Comprehensive activity analysis with cross-activity comparison |

---

## 2. System Context

```
┌─────────────────────────────────────────────────────────────────────┐
│                        External Systems                             │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌───────────────────┐   │
│  │  Strava   │  │  Weather │  │   OSM    │  │ MCP AI Services   │   │
│  │  (import) │  │  APIs    │  │  Tiles   │  │ (Coach/Moderator) │   │
│  └─────┬────┘  └────┬─────┘  └────┬─────┘  └────────┬──────────┘   │
│        │             │             │                  │              │
└────────┼─────────────┼─────────────┼──────────────────┼──────────────┘
         │             │             │                  │
    ┌────▼─────────────▼─────────────▼──────────────────▼────┐
    │                    OOLIMPICA PLATFORM                    │
    │                                                         │
    │  ┌─────────────────────────────────────────────────┐    │
    │  │              API Gateway / Edge                  │    │
    │  │   (Load Balancing, AuthN, Rate Limiting, WS)    │    │
    │  └──────────────────────┬──────────────────────────┘    │
    │                         │                               │
    │  ┌──────────────────────▼──────────────────────────┐    │
    │  │            Application Services                  │    │
    │  │  (Rust Modular Monolith + Python Sidecars)       │    │
    │  └──────────────────────┬──────────────────────────┘    │
    │                         │                               │
    │  ┌──────────────────────▼──────────────────────────┐    │
    │  │              Data & Messaging Layer               │    │
    │  │  (PostgreSQL+PostGIS+TimescaleDB, Redis, NATS,   │    │
    │  │   S3-compatible Object Store, Meilisearch)       │    │
    │  └─────────────────────────────────────────────────┘    │
    └─────────────────────────────────────────────────────────┘
         │             │             │                  │
    ┌────▼────┐   ┌────▼────┐  ┌────▼────┐      ┌─────▼─────┐
    │  Vue 3  │   │ Flutter │  │ Flutter │      │  Support  │
    │ Web PWA │   │ Android │  │   iOS   │      │  Web UI   │
    └─────────┘   └─────────┘  └─────────┘      └───────────┘
```

See [C4 diagrams](diagrams/c4-context.md) for formal C4 model.

---

## 3. Guiding Principles

| # | Principle | Rationale |
|---|-----------|-----------|
| GP-1 | **Modular Monolith First** | Startup budget; clear module boundaries allow later extraction into microservices |
| GP-2 | **Offline-First Design** | Activity Designer and Live Tracking must work without connectivity |
| GP-3 | **Activity as Smart Contract** | Activities follow a deterministic state machine: Draft → Published → Active → Completed → Archived |
| GP-4 | **Activity IR as Single Source of Truth** | All designer interfaces (Visual, Wizard, DSL) compile to a deterministic **Activity IR**; execution and scoring run only IR, never UI objects. This ensures consistency across clients, offline/online, and makes Activities truly contract-like. (Adopted from legacy architecture) |
| GP-5 | **Event-First Ingest** | All data entering the system — tracking points, designer edits, oracle messages, moderation events — is modeled as **append-only event streams**. Authoritative state is derived by replaying the event log deterministically. (Adopted from legacy architecture) |
| GP-6 | **Control Plane / Realtime Plane Split** | CRUD operations (activities, social, auth) are separated from high-throughput realtime operations (tracking, messaging, scoring) at the architectural level, allowing independent scaling. (Adopted from legacy architecture) |
| GP-7 | **Plugin-Over-Builtin** | Coach, moderation, oracle, and integration points are all pluggable |
| GP-8 | **Database Portability** | Use a repository/query abstraction layer; avoid PostgreSQL-only features in application logic |
| GP-9 | **CQRS for Read-Heavy Paths** | Separate read models for feeds, analytics, and leaderboards |
| GP-10 | **Defense in Depth** | MFA, ABAC policy engine, input validation, rate limiting, content moderation at multiple layers |
| GP-11 | **Test-Driven Development** | Every line of production code is written in response to a failing test. Tests serve as both specification and documentation. The Red-Green-Refactor cycle governs all development — human and agent alike. See [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) for the TDD workflow. |

---

## 4. Domain Model

### 4.1 Core Aggregates

```
┌──────────────────────────────────────────────────────────────────┐
│                         DOMAIN MODEL                             │
│                                                                  │
│  ┌──────────┐    creates    ┌────────────────┐                   │
│  │  User    ├──────────────►│  Activity       │                  │
│  │ (Person) │               │  Definition     │                  │
│  └────┬─────┘               │  (Template)     │                  │
│       │                     └───────┬─────────┘                  │
│       │ belongs to                  │ instantiates               │
│       ▼                             ▼                            │
│  ┌──────────┐          ┌────────────────────┐                    │
│  │Community │          │  Activity Instance  │                   │
│  │  /Group  │          │  (Live Execution)   │                   │
│  └────┬─────┘          └─────────┬──────────┘                    │
│       │ contains                 │ produces                      │
│       ▼                          ▼                               │
│  ┌──────────┐          ┌────────────────────┐                    │
│  │  Group   │          │  Activity Result    │                   │
│  │Hierarchy │          │  (Protocol/Score)   │                   │
│  │(≤16 deep)│          └────────────────────┘                    │
│  └──────────┘                                                    │
│                                                                  │
│  ┌──────────┐          ┌────────────────────┐                    │
│  │  Oracle  │─────────►│  Oracle Message     │                   │
│  │(User/Ext)│          │  (Structured Data)  │                   │
│  └──────────┘          └────────────────────┘                    │
└──────────────────────────────────────────────────────────────────┘
```

### 4.2 Core Entities

#### User (Individual)
- Globally unique identity with MFA credentials
- Profile, avatar, bio, sport preferences
- System roles: `Individual`, `Owner`, `Moderator`, `Oracle`, `TechSupport`
- Activity roles: defined per-activity (athlete, coach, judge, etc.) — these are protocol roles, not system permissions

#### Activity Definition (Template / Smart Contract Blueprint)
- **Sport**: selected from catalog or user-created
- **Name**: competition title
- **Type**: Individual / Group
- **Openness**: Open / Closed / Limited-entry (with membership rules)
- **Locality**: Local (with geofence/region) / Global
- **Time Constraints**: bounded interval / unbounded / recurring
- **Scoring Rules**: parameters (time, distance, iterations, custom metrics), aggregation functions, ranking logic
- **Data Sources**: smartphone GPS, file upload, sensor telemetry, oracle input, external API
- **Map/Route**: optional route definition on OSM with geofence checkpoints
- **Oracle Configuration**: which oracles can submit data, message format schema
- **Additional Settings**: participation fees, prize money, age limits, equipment requirements, custom fields
- **DSL Code**: optional Starlark script for complex scoring/validation logic
- **State Machine Definition**: allowed transitions and trigger conditions
- **Compiled Activity IR**: the deterministic intermediate representation (see below)

#### Activity IR (Intermediate Representation) — *adopted from legacy architecture*

The Activity IR is the **single deterministic artifact** that all three designer interfaces produce and that the runtime executes. This is the architectural cornerstone that makes Activities truly "contract-like":

```
  Visual Editor ──────┐
                      │    ┌─────────────┐    ┌────────────────────┐
  Creation Wizard ────┼───►│  IR Compiler │───►│   Activity IR       │
                      │    └─────────────┘    │   (deterministic,   │
  Starlark DSL ───────┘          │            │    serializable,    │
                           Validation:        │    versionable)     │
                           - schema checks    └─────────┬──────────┘
                           - resource limits            │
                           - policy checks              │ executed by
                           - source/locality            ▼
                             constraints         ┌──────────────┐
                                                 │ Scoring      │
                                                 │ Engine       │
                                                 │ (det. eval   │
                                                 │  over event  │
                                                 │  log)        │
                                                 └──────────────┘
```

**Key properties of the IR:**
- **Deterministic**: same IR + same event log = same scores/results, always.
- **Serializable**: stored as versioned binary/JSON; portable across server and client.
- **Sandboxed**: scoring functions in the IR execute with CPU/memory/time limits.
- **Offline-consistent**: the same IR can be evaluated on mobile (for preview/validation) and on the server (for authoritative results).
- **Versionable**: immutable once published; modifications create a new version.

The IR contains:
- Structural definition (sport, type, openness, locality, time, roles, sources)
- Scoring bytecode (compiled from visual formula builder or Starlark)
- State transition rules (when to move between lifecycle states)
- Validation rules (geofence checks, source acceptance, oracle schema)
- Map/route geometry (for route-accuracy evaluation)

See [ADR-006](adr/ADR-006-activity-ir.md) for full rationale.

#### Activity Instance (Live Execution)
- References an Activity Definition
- Current state in lifecycle: `Scheduled → Active → Paused → Completed → Archived`
- Participant roster with assigned activity-roles
- Real-time tracking data streams
- Accumulated oracle messages
- Computed scores and standings (materialized view, updated in real-time)

#### Activity Result (Protocol)
- Final scores, rankings, statistics
- Signed by oracle/judges (future: cryptographic signatures)
- Immutable once finalized

#### Community
- Named group of individuals
- Single-level: cannot contain other communities
- Has owner(s) and moderator(s)
- Has its own forum and activity feed

#### Group (Multi-level)
- Can contain individuals, communities, and other groups
- Maximum nesting depth: **16 levels**
- **Guaranteed acyclic** (enforced by the system via ancestry path check)
- Examples: Team → Club → League → Federation → Olympic Committee
- Has owner(s) and moderator(s)

#### Oracle
- A registered user or external service
- Writes structured messages in a defined schema
- Messages are consumed by Activity Instances for automated actions (scoring, state transitions)
- Examples: judges, GPS trackers in equipment, weather services

### 4.3 Activity Lifecycle (State Machine)

```
                    ┌──────────┐
                    │  DRAFT   │ ◄── Created in Designer
                    └────┬─────┘
                         │ publish()
                         ▼
                    ┌──────────┐
                    │PUBLISHED │ ◄── Visible, accepting participants
                    └────┬─────┘
                         │ start() / scheduled time
                         ▼
                    ┌──────────┐     pause()    ┌──────────┐
                    │  ACTIVE  │ ──────────────►│  PAUSED  │
                    └────┬─────┘ ◄──────────────┘──────────┘
                         │         resume()
                         │ complete() / end condition
                         ▼
                    ┌──────────┐
                    │COMPLETED │ ◄── Results computed, protocol generated
                    └────┬─────┘
                         │ archive()
                         ▼
                    ┌──────────┐
                    │ ARCHIVED │ ◄── Read-only historical record
                    └──────────┘

  At any state (except ARCHIVED):
    cancel() ──► CANCELLED
```

---

## 5. Functional Architecture (Modes)

### Mode 1: Live Tracking

**Primary function:** Real-time activity recording and data exchange during competitions.

| Component | Responsibility |
|---|---|
| **Tracking Engine** | Ingests GPS coordinates, sensor data, telemetry at high frequency |
| **Stream Processor** | Normalizes, validates, and routes tracking data |
| **Real-time Broadcaster** | Pushes updates to spectators, team members, coaches via WebSocket |
| **Messaging Subsystem** | In-activity chat between participants (team chat, athlete-coach) |
| **Offline Buffer** | Records data to local storage when offline; syncs when connected |
| **Map Renderer** | Displays live positions on OSM map; evaluates route accuracy |
| **Scoring Engine** | Applies activity rules to incoming data; updates standings in real-time |

**Data flow:**
```
Smartphone/Sensor → Local Buffer → [Sync] → Gateway → Stream Processor
    → Scoring Engine → Real-time Broadcaster → Connected Clients
                    → TimescaleDB (time-series storage)
                    → Activity Instance (state update)
```

### Mode 2: Analytics

| Component | Responsibility |
|---|---|
| **Activity Analyzer** | Post-activity statistical analysis (pace, heart rate zones, splits) |
| **Comparison Engine** | Cross-activity comparison (personal bests, peer comparison) |
| **Visualization Service** | Charts, heatmaps, route overlays |
| **Export Service** | PDF reports, data export |

Analytics is read-heavy and can tolerate eventual consistency. Implemented as a **Python service** consuming materialized views and time-series data.

### Mode 3: Coach-Consultant

A pluggable system with four provider types:

| Provider | Implementation |
|---|---|
| **Built-in Coach** | Rule-based recommendations engine (Rust) |
| **Third-party Plugin** | Plugin API (REST/gRPC) with marketplace |
| **MCP AI Server** | Model Context Protocol integration for LLM-based coaching |
| **Human Expert** | Real-time messaging channel with coaching UI overlay |

Coach providers are registered per-activity or per-user. The **Coach Gateway** normalizes all provider interfaces into a unified recommendation stream.

### Mode 4: Social Network

| Component | Responsibility |
|---|---|
| **Feed Service** | Aggregated activity feeds for individuals, communities, groups |
| **Forum Service** | Threaded discussions per community/group |
| **Publication Service** | Rich posts with activity results, photos, videos |
| **Messaging Service** | Direct and group messaging |
| **Media Service** | Photo/video upload, transcoding, CDN delivery |
| **Notification Service** | Push notifications, email digests |

### Mode 5: Activity Designer

**The killer feature.** See [Section 7](#7-activity-designer--deep-dive) for deep dive.

---

## 6. Service Architecture

### 6.1 Phased Evolution Strategy

The system follows a **Modular Monolith → Microservices** evolution path (see [ADR-001](adr/ADR-001-modular-monolith.md)).

#### Phase 1 — MVP (Months 1–6): Modular Monolith with Dedicated Realtime Gateway

The architecture is split into two planes from day one — the **Control Plane** (CRUD, auth, social, designer) and the **Realtime Plane** (tracking, messaging, scoring). This split is adopted from the legacy architecture because the two planes have fundamentally different connection profiles, scaling characteristics, and latency requirements.

```
┌─────────────────────────────────────────────────────────────────────┐
│                          Edge Layer                                  │
│                                                                      │
│  ┌───────────────────┐          ┌────────────────────────────────┐   │
│  │  API Gateway       │          │  Realtime Gateway (Rust)       │   │
│  │  (HTTP/gRPC)       │          │  (WebSocket; QUIC in future)   │   │
│  │  - REST routing    │          │  - Long-lived connections      │   │
│  │  - Auth verify     │          │  - Per-user/device/activity    │   │
│  │  - Rate limiting   │          │    rate limits & backpressure  │   │
│  └────────┬──────────┘          │  - Sharded by activity_id      │   │
│           │                      └──────────┬─────────────────────┘   │
└───────────┼─────────────────────────────────┼────────────────────────┘
            │                                 │
            ▼                                 ▼
┌───────────────────────────┐  ┌──────────────────────────────────────┐
│     Control Plane          │  │        Realtime Plane                 │
│     (Rust Monolith)        │  │        (Rust Monolith — same binary  │
│                            │  │         but logically separated)      │
│  ┌────────┐ ┌──────────┐  │  │                                       │
│  │  Auth  │ │ Activity │  │  │  ┌──────────┐ ┌──────────┐            │
│  │  +IAM  │ │ Service  │  │  │  │ Tracking │ │ Scoring  │            │
│  ├────────┤ ├──────────┤  │  │  │ Ingest   │ │ Engine   │            │
│  │Designer│ │  Social  │  │  │  ├──────────┤ │(det. IR  │            │
│  │ + IR   │ │  /Feed   │  │  │  │Messaging │ │ eval over│            │
│  │Compiler│ │  /Forum  │  │  │  │/Presence │ │ event log│)           │
│  ├────────┤ ├──────────┤  │  │  └──────────┘ └──────────┘            │
│  │ Oracle │ │Moderation│  │  │                                       │
│  │ Router │ │ +Support │  │  │  Internal Event Bus → NATS JetStream  │
│  ├────────┤ ├──────────┤  │  └──────────────────────────────────────┘
│  │  Maps  │ │  Media   │  │
│  │        │ │/Notific. │  │
│  └────────┘ └──────────┘  │
│                            │
│  Internal Event Bus        │
│  (tokio broadcast)         │
└───────────┬────────────────┘
            │ gRPC
  ┌─────────┼──────────────────────────┐
  │         │                          │
  ▼         ▼                          ▼
┌─────────┐ ┌──────────┐  ┌────────────────┐
│ Python  │ │ Python   │  │ Python         │
│Analytics│ │DSL/Coach │  │ Moderation     │
│ Sidecar │ │ Sidecar  │  │ Sidecar        │
└─────────┘ └──────────┘  └────────────────┘
```

**Why separate the Realtime Gateway from day one** (adopted from legacy architecture):
- The API Gateway handles short-lived HTTP request/response cycles (median 50ms)
- The Realtime Gateway holds long-lived WebSocket connections (hours/days) for tracking and messaging
- Their scaling axes are different: API Gateway scales by request throughput; RT Gateway scales by connection count
- Backpressure and rate limiting per-device/per-activity is critical at the RT Gateway level to protect the NATS bus from saturation
- Sharding RT connections by `activity_id` isolates hot activities

**Key from legacy architecture — Event-first ingest and deterministic scoring:**
- All tracking data, oracle messages, and designer edits enter as **append-only events** on NATS JetStream
- The **Scoring Engine evaluates deterministically over the event log** — authoritative scores come from replaying events, not from processing real-time streams
- Realtime views are **eventual** (fast, best-effort); authoritative results are **deterministic** (event log replay)

#### Phase 2 — Growth (Months 6–12): Extract Realtime Plane

- **Realtime Gateway** is already separate; now scale it independently
- **Tracking Ingest + Scoring Engine** → extract from monolith into a dedicated Rust service
- **Messaging/Presence** → extract into a dedicated Rust service
- Inter-service communication fully transitions to NATS
- Add read replicas for PostgreSQL; partition time-series more aggressively

#### Phase 3 — Scale (12+ months): Full Service Extraction

- Selective extraction from Control Plane: Social/Media, Analytics
- Introduce Kafka if ordering/throughput guarantees exceed NATS JetStream capabilities
- Regional realtime edges with centralized control-plane writes
- Service mesh (Linkerd) for observability and traffic management

### 6.2 Module Catalog

#### Edge Layer

| Module | Language | Deployment | Responsibility |
|--------|----------|------------|----------------|
| `ool-api-gateway` | Rust | Standalone | HTTP/gRPC routing, auth verification, rate limiting |
| `ool-rt-gateway` | Rust | Standalone | WebSocket termination (QUIC in future), per-device/activity rate limits, backpressure, connection sharding by activity_id |

#### Control Plane (Rust Monolith)

| Module | Language | Responsibility |
|--------|----------|----------------|
| `ool-auth` | Rust | Registration, login, MFA (TOTP), session management, device binding |
| `ool-iam` | Rust | ABAC policy engine, scenario-based authorization, permission evaluation |
| `ool-activity` | Rust | Activity definition CRUD, lifecycle management, state machine |
| `ool-designer` | Rust | Visual editor backend, wizard logic, preset management |
| `ool-ir` | Rust | **Activity IR compiler and validator** — compiles Visual/Wizard/DSL output into deterministic IR; validation pipeline (schema + static checks + resource limits + policy checks) |
| `ool-social` | Rust | Community/group management, hierarchy enforcement (closure table) |
| `ool-feed` | Rust | Activity feed generation (fan-out-on-write/read) |
| `ool-forum` | Rust | Threaded discussions, per-community/group forums |
| `ool-oracle` | Rust | Oracle registration, message routing and normalization, schema validation |
| `ool-media` | Rust | Upload, processing, CDN integration for photos/videos |
| `ool-maps` | Rust | OSM tile serving, route definition, geofencing, route accuracy |
| `ool-notification` | Rust | Push notifications, email, in-app alerts |
| `ool-moderation-core` | Rust | Moderation policy enforcement, content report handling |
| `ool-support` | Rust | Ticketing, escalation (L1→L2→L3), support agent tools |
| `ool-audit` | Rust | **Append-only audit/event log** — privileged actions, moderation decisions, security events |

#### Realtime Plane (Rust — same binary in Phase 1, separate services in Phase 2)

| Module | Language | Responsibility |
|--------|----------|----------------|
| `ool-tracking` | Rust | GPS/sensor/telemetry data ingestion, normalization, file import (GPX/FIT/TCX), deduplication |
| `ool-scoring` | Rust | **Deterministic IR evaluation over event log**; real-time scoring; leaderboard computation |
| `ool-messaging` | Rust | Real-time messaging (1:1, group, in-activity), presence |

#### Python Sidecars (separate processes, connected via gRPC)

| Module | Language | Responsibility |
|--------|----------|----------------|
| `ool-analytics` | Python | Post-activity analysis, comparison, visualization data |
| `ool-dsl-runtime` | Python | Starlark DSL execution, compilation to Activity IR |
| `ool-coach` | Python | Built-in coach logic, MCP AI gateway, third-party plugin management |
| `ool-moderation-mcp` | Python | MCP moderation integration, AI content screening, compliance |
| `ool-integration` | Python | Strava import, external service connectors |

#### Shared Libraries

| Crate | Responsibility |
|-------|----------------|
| `ool-domain` | Core domain types (User, Activity, Community, Group, Oracle, ActivityIR) |
| `ool-events` | Domain event definitions, event bus abstraction, event log traits |
| `ool-db` | Database abstractions, repository traits, connection pooling |
| `ool-common` | Utilities, configuration, error handling |

### 6.3 Inter-Module Communication

```
┌─────────────────────────────────────────────────┐
│                Communication Patterns             │
│                                                   │
│  Phase 1 (In-Process):                            │
│    Module A ──fn call──► Module B                 │
│    Module A ──event bus──► Module C (async)        │
│    Rust ──gRPC──► Python Sidecar                  │
│                                                   │
│  Phase 2+ (Distributed):                          │
│    Service A ──gRPC──► Service B (sync)            │
│    Service A ──NATS──► Service C (async)           │
│    Service A ──NATS JetStream──► Service D (durable)│
└─────────────────────────────────────────────────┘
```

---

## 7. Activity Designer — Deep Dive

The Activity Designer is the platform's **killer feature**, offering three levels of flexibility through three distinct interfaces.

### 7.1 Three Interface Tiers

#### Tier 1: Visual (Graphical) Editor

- **Purpose:** Modify existing presets or other published activities
- **Interface:** Drag-and-drop Vue component with form panels
- **Capabilities:**
  - Edit all activity parameters through visual controls
  - Map editor with route drawing (polyline on OSM)
  - Scoring rule builder (visual expression editor)
  - Preview mode showing participant experience
  - Works fully offline (Vue PWA + local state)

#### Tier 2: Creation Wizard

- **Purpose:** Step-by-step guided creation of new activities
- **Interface:** Multi-step wizard (conversational UI)
- **Steps:**
  1. **Sport Selection** — pick from catalog or define new sport
  2. **Basic Info** — name, description, imagery
  3. **Type & Structure** — individual/group, team sizes, roles
  4. **Openness** — open/closed/limited-entry with eligibility rules
  5. **Locality** — local (region/geofence) or global; optional map route
  6. **Time** — interval, schedule, or unlimited
  7. **Data Sources** — smartphone, file upload, sensors, oracles, APIs
  8. **Scoring** — parameters, formulas, ranking method
  9. **Additional Settings** — fees, prizes, age limits, equipment, custom fields
  10. **Review & Publish** — summary with option to refine via Tier 1 editor
- **Works offline** with sync-on-connect

#### Tier 3: DSL (Starlark)

- **Purpose:** Maximum flexibility for complex, custom activity logic
- **Language:** **Starlark** (Python-like, sandboxed, deterministic — see [ADR-002](adr/ADR-002-dsl-starlark.md))
- **Runtime:** `starlark-rust` crate embedded in the Rust backend; Python Starlark runtime as fallback
- **Capabilities:**
  - Define custom scoring functions
  - Complex eligibility rules
  - Multi-stage competition logic (qualifications → finals)
  - Custom oracle message processing
  - Conditional state transitions
  - Integration hooks for external data

**Example DSL (Starlark):**
```python
# activity: Alabama Down Pillow Kicking Federation Championships
activity = Activity(
    sport = Sport("Cross-Country Down Pillow Kicking"),
    name = "Alabama Federation Championships 2026",
    type = ActivityType.GROUP,
    openness = Openness.LIMITED,
    membership = MembershipRule(
        federation = "alabama-dpk-federation",
        require_active = True,
    ),
    locality = Locality.LOCAL,
    geofence = Geofence.from_region("Alabama, US"),
    route = Route.from_gpx("championship_route.gpx"),
    time = TimeInterval(
        start = "2026-06-15T08:00:00Z",
        end = "2026-06-15T18:00:00Z",
    ),
)

activity.add_role("athlete", min=10, max=50)
activity.add_role("judge", min=3, max=5)
activity.add_role("pillow_tracker", oracle=True)

activity.add_data_source(DataSource.GPS_TRACKER, role="pillow_tracker")
activity.add_data_source(DataSource.ORACLE, role="judge")

def score(participant, events):
    """Custom scoring: distance × style_points / time_seconds"""
    distance = sum(e.distance for e in events if e.type == "pillow_hit")
    style = avg(e.data["style_score"] for e in events if e.source_role == "judge")
    time = participant.elapsed_seconds
    return (distance * style) / max(time, 1)

activity.scoring = ScoringRule(
    function = score,
    rank_by = "desc",
    tiebreaker = "earliest_finish",
)

activity.settings.update(
    entry_fee = Money(25, "USD"),
    prize_pool = Money(500, "USD"),
    min_age = 16,
    equipment = ["regulation_pillow", "helmet"],
)
```

### 7.2 Designer Data Model

```
ActivityDefinition
├── id: UUID
├── version: u32 (immutable versions, copy-on-write)
├── author_id: UUID (User)
├── sport_id: UUID
├── name: String
├── description: Text
├── activity_type: Enum(Individual, Group)
├── openness: Enum(Open, Closed, Limited)
├── membership_rules: JSON (eligibility criteria)
├── locality: Enum(Local, Global)
├── geofence: Option<Geometry> (PostGIS)
├── route: Option<LineString> (PostGIS)
├── time_constraint: TimeConstraint
│   ├── type: Enum(Bounded, Unbounded, Recurring)
│   ├── start: Option<DateTime>
│   └── end: Option<DateTime>
├── roles: Vec<RoleDefinition>
│   ├── name: String
│   ├── is_oracle: bool
│   ├── min_count: Option<u32>
│   └── max_count: Option<u32>
├── data_sources: Vec<DataSourceConfig>
│   ├── type: Enum(SmartphoneGPS, FileUpload, Sensor, Oracle, ExternalAPI)
│   ├── required_role: Option<String>
│   └── schema: JSON (expected data format)
├── scoring: ScoringConfig
│   ├── parameters: Vec<ScoringParameter>
│   ├── formula: Option<Expression> (visual builder output)
│   ├── dsl_code: Option<String> (Starlark source)
│   └── rank_order: Enum(Asc, Desc)
├── map_config: Option<MapConfig>
│   ├── base_layer: Enum(OSM, Satellite, Terrain)
│   ├── route: Option<GeoJSON>
│   ├── checkpoints: Vec<GeoPoint>
│   └── route_tolerance_meters: Option<f64>
├── additional_settings: JSON (extensible key-value)
├── state: Enum(Draft, Published, Deprecated)
├── created_at: DateTime
├── updated_at: DateTime
└── parent_id: Option<UUID> (forked from)
```

### 7.3 Three Interfaces, One Engine — The IR Compilation Pipeline

*This design principle is adopted from the legacy architecture and is central to the smart-contract analogy.*

All three designer interfaces produce different intermediate formats, but they all **compile to the same deterministic Activity IR** via the `ool-ir` module. The runtime (scoring engine, state machine, route evaluation) executes **only the IR**, never UI objects.

```
┌──────────────────────────────────────────────────────────────────┐
│              Activity Designer → IR Compilation Pipeline           │
│                                                                   │
│  ┌───────────────┐                                                │
│  │ Visual Editor │──► Graph Model (stages, inputs, constraints)   │
│  │  (Tier 1)     │                          │                     │
│  └───────────────┘                          │                     │
│                                             ▼                     │
│  ┌───────────────┐                 ┌────────────────┐             │
│  │ Wizard        │──► Structured ──►│  IR Compiler   │             │
│  │  (Tier 2)     │   Answers       │  (ool-ir)      │             │
│  └───────────────┘                 │                │             │
│                                    │  1. Schema     │             │
│  ┌───────────────┐                 │     validation │             │
│  │ Starlark DSL  │──► AST ────────►│  2. Static     │             │
│  │  (Tier 3)     │   (sandboxed)   │     checks     │             │
│  └───────────────┘                 │  3. Resource   │             │
│                                    │     limits     │             │
│                                    │  4. Policy     │             │
│                                    │     checks     │             │
│                                    │  5. Source/    │             │
│                                    │     locality   │             │
│                                    │     constraints│             │
│                                    └───────┬────────┘             │
│                                            │                      │
│                                            ▼                      │
│                                   ┌────────────────┐              │
│                                   │  Activity IR    │              │
│                                   │  (deterministic │              │
│                                   │   serializable  │              │
│                                   │   versionable)  │              │
│                                   └────────┬───────┘              │
│                                            │                      │
│                            ┌───────────────┼──────────────┐       │
│                            ▼               ▼              ▼       │
│                     ┌──────────┐   ┌──────────┐  ┌────────────┐   │
│                     │ Scoring  │   │  State   │  │  Route     │   │
│                     │ Engine   │   │ Machine  │  │ Evaluator  │   │
│                     │(det.eval │   │(lifecycle│  │(geofence + │   │
│                     │ over     │   │ transi-  │  │ accuracy)  │   │
│                     │ event log│)  │ tions)   │  │            │   │
│                     └──────────┘   └──────────┘  └────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

See [ADR-006](adr/ADR-006-activity-ir.md) for full design of the IR format.

### 7.4 DSL Sandbox Architecture

```
┌────────────────────────────────────────────┐
│         DSL Execution Sandbox               │
│                                             │
│  ┌───────────┐    ┌─────────────────────┐   │
│  │ Starlark  │    │   Standard Library   │   │
│  │  Parser   │    │  (Activity, Scoring, │   │
│  │           │    │   Geofence, Oracle)  │   │
│  └─────┬─────┘    └──────────┬──────────┘   │
│        │                     │               │
│        ▼                     ▼               │
│  ┌─────────────────────────────────────┐     │
│  │        Starlark Evaluator           │     │
│  │   (starlark-rust, CPU-limited,      │     │
│  │    memory-limited, no I/O,          │     │
│  │    deterministic execution)         │     │
│  └──────────────────┬──────────────────┘     │
│                     │                        │
│                     ▼                        │
│  ┌─────────────────────────────────────┐     │
│  │    Activity IR (compiled output)     │     │
│  │    (not ActivityDefinition JSON —    │     │
│  │     the deterministic IR bytecode)   │     │
│  └─────────────────────────────────────┘     │
└────────────────────────────────────────────┘
```

**Constraints:**
- Max execution time: 5 seconds
- Max memory: 64 MB
- No filesystem or network access
- Deterministic: same inputs always produce same outputs
- Starlark stdlib provides domain-specific types (Activity, Scoring, Route, etc.)
- Output is **Activity IR**, not raw JSON — the IR is what gets stored, versioned, and executed

---

## 8. Live Tracking — Deep Dive

### 8.1 Data Ingestion Pipeline

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│ Smartphone  │     │ File Upload │     │   Sensor    │
│  (GPS+IMU)  │     │(GPX/FIT/TCX)│     │  (BLE/ANT+) │
└──────┬──────┘     └──────┬──────┘     └──────┬──────┘
       │                   │                   │
       │  WebSocket        │  HTTP POST        │  WebSocket
       ▼                   ▼                   ▼
┌──────────────────────────────────────────────────────┐
│                   API Gateway                         │
│  (WebSocket termination, auth, rate limiting)         │
└──────────────────────────┬───────────────────────────┘
                           │
                           ▼
┌──────────────────────────────────────────────────────┐
│               Tracking Ingestion Service              │
│                                                       │
│  ┌────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │ Normalizer │  │  Validator   │  │ Deduplicator │  │
│  │ (unified   │  │ (geofence,   │  │ (idempotent  │  │
│  │  format)   │  │  bounds,     │  │  processing) │  │
│  │            │  │  rate check) │  │              │  │
│  └─────┬──────┘  └──────┬───────┘  └──────┬───────┘  │
│        └────────────────┼──────────────────┘          │
│                         ▼                             │
│  ┌──────────────────────────────────────────────┐     │
│  │           Event Router (NATS)                 │     │
│  └──────┬──────────┬──────────┬─────────────────┘     │
└─────────┼──────────┼──────────┼───────────────────────┘
          │          │          │
     ┌────▼───┐ ┌────▼───┐ ┌───▼────────┐
     │Scoring │ │Realtime│ │TimescaleDB │
     │Engine  │ │Fanout  │ │  (store)   │
     └────────┘ └────────┘ └────────────┘
```

### 8.2 Offline Tracking

```
┌─────────────────────────────────────────┐
│          Mobile Device (Flutter)         │
│                                          │
│  ┌──────────┐    ┌───────────────────┐   │
│  │   GPS    │───►│  Local Tracking   │   │
│  │  Sensor  │    │    Buffer         │   │
│  └──────────┘    │  (SQLite + file)  │   │
│                  └─────────┬─────────┘   │
│                            │              │
│  ┌─────────────────────────▼───────────┐  │
│  │       Sync Manager                   │  │
│  │  - Connectivity detection            │  │
│  │  - Incremental sync (delta-based)    │  │
│  │  - Conflict resolution (LWW + CRDT)  │  │
│  │  - Bandwidth-adaptive batching       │  │
│  └──────────────────────┬──────────────┘  │
│                         │ when online      │
└─────────────────────────┼─────────────────┘
                          ▼
                   ┌──────────────┐
                   │  API Gateway │
                   └──────────────┘
```

### 8.3 Map & Route Tracking

- **Map tiles:** Self-hosted OSM vector tiles via **Martin** (Rust tile server) or **Protomaps** (PMTiles on S3)
- **Offline maps:** Pre-downloaded vector tile regions stored on device
- **Route accuracy:** Real-time comparison of participant GPS track vs. defined route using Fréchet distance algorithm
- **Geofencing:** PostGIS `ST_Contains` / `ST_DWithin` for checkpoint detection
- **Visualization:** MapLibre GL JS (web) / `flutter_map` (mobile) with live position overlay

---

## 9. Real-Time Architecture

See [ADR-003](adr/ADR-003-realtime-architecture.md) for detailed rationale.

### 9.1 Connection Management

```
┌──────────────────────────────────────────────┐
│              WebSocket Gateway                │
│  (Rust, Tokio, horizontal scaling)            │
│                                               │
│  ┌───────────────────────────────────────┐    │
│  │  Connection Manager                    │    │
│  │  - Per-connection actor (lightweight)  │    │
│  │  - Auth token validation on connect    │    │
│  │  - Heartbeat / keepalive              │    │
│  │  - Graceful reconnection support      │    │
│  │  - Backpressure handling              │    │
│  └───────────────────────────────────────┘    │
│                                               │
│  ┌───────────────────────────────────────┐    │
│  │  Subscription Manager                  │    │
│  │  - Topic-based subscriptions           │    │
│  │  - activity:{id}:tracking              │    │
│  │  - activity:{id}:chat                  │    │
│  │  - user:{id}:notifications             │    │
│  │  - community:{id}:feed                 │    │
│  └───────────────────────────────────────┘    │
└──────────────────────┬───────────────────────┘
                       │
                       ▼
            ┌─────────────────────┐
            │       NATS          │
            │  (Pub/Sub cluster)  │
            └─────────────────────┘
```

### 9.2 Latency Budget (p95 < 1s target)

| Stage | Budget | Notes |
|-------|--------|-------|
| Client → Gateway | 50ms | CDN edge, keep-alive connections |
| Gateway → Service | 10ms | In-process (Phase 1), gRPC (Phase 2+) |
| Service processing | 100ms | Validation, scoring, persistence |
| NATS pub/sub | 5ms | In-region cluster |
| Gateway → Client | 50ms | WebSocket push |
| **Total** | **~215ms** | Well within 1s budget with margin for spikes |

### 9.3 Scaling for 1M Concurrent Connections

- Each WebSocket gateway instance handles ~50K connections (tuned `tokio` runtime)
- **20 gateway instances** for 1M connections
- Stateless gateways; subscription state in NATS
- Gateway instances behind L4 load balancer (sticky sessions for WS)
- NATS cluster with 3–5 nodes for pub/sub
- Redis cluster for ephemeral state (online presence, typing indicators)

---

## 10. Data Architecture

### 10.1 Database Topology

```
┌─────────────────────────────────────────────────────────────┐
│                    PostgreSQL Cluster                         │
│                                                              │
│  ┌──────────────────┐  Extensions:                           │
│  │  Primary (Write) │  - PostGIS (geospatial)                │
│  └────────┬─────────┘  - TimescaleDB (time-series)           │
│           │             - pg_trgm (full-text search)          │
│    Streaming             - pgcrypto (encryption)              │
│    Replication           - pg_partman (table partitioning)    │
│           │                                                   │
│  ┌────────▼─────────┐                                        │
│  │ Replica(s) (Read)│  ◄── Analytics, feed queries            │
│  └──────────────────┘                                        │
└─────────────────────────────────────────────────────────────┘

┌───────────────┐  ┌────────────────┐  ┌──────────────────────┐
│  Redis Cluster │  │ NATS JetStream │  │ S3-Compatible Store  │
│  - Sessions    │  │ - Event log    │  │ - Media files        │
│  - Cache       │  │ - Durable subs │  │ - GPX/FIT/TCX uploads│
│  - Rate limits │  │ - Work queues  │  │ - Offline map tiles  │
│  - Presence    │  │                │  │ - DSL artifacts      │
│  - Feed hot    │  │                │  │ - Activity IR blobs  │
│    keys        │  │                │  │                      │
└───────────────┘  └────────────────┘  └──────────────────────┘

┌────────────────┐  ┌──────────────────────────────────────────┐
│  Meilisearch   │  │  Audit/Event Log (append-only)            │
│  - Users       │  │  - Privileged actions                     │
│  - Activities  │  │  - Moderation decisions                   │
│  - Communities │  │  - Security events (login, MFA, device)   │
│  - Forum posts │  │  - Stored in PostgreSQL + NATS JetStream  │
└────────────────┘  │  - Tamper-evident; retained for compliance │
                    └──────────────────────────────────────────┘
```

### 10.2 Schema Strategy

Each module owns its own schema within the shared PostgreSQL database. Cross-module data access is through **published views** or **domain events** — never direct table access.

| Schema | Owner Module | Key Tables |
|--------|-------------|------------|
| `auth` | ool-auth | `users`, `credentials`, `sessions`, `totp_secrets`, `devices` |
| `iam` | ool-iam | `policies`, `roles`, `role_assignments`, `policy_cache` |
| `activity` | ool-activity | `activity_definitions`, `activity_instances`, `participants`, `activity_roles` |
| `ir` | ool-ir | `activity_ir_blobs`, `ir_versions`, `ir_validations` |
| `tracking` | ool-tracking | `tracking_points` (hypertable), `tracking_sessions`, `sensor_readings` |
| `scoring` | ool-scoring | `scores`, `leaderboards`, `scoring_rules` |
| `social` | ool-social | `communities`, `groups`, `group_hierarchy`, `memberships` |
| `feed` | ool-feed | `feed_events`, `publications`, `reactions` |
| `forum` | ool-forum | `threads`, `posts`, `forum_configs` |
| `messaging` | ool-messaging | `conversations`, `messages`, `message_read_status` |
| `media` | ool-media | `media_objects`, `media_variants` |
| `maps` | ool-maps | `routes` (geometry), `geofences` (geometry), `map_layers` |
| `oracle` | ool-oracle | `oracle_registrations`, `oracle_messages`, `message_schemas` |
| `moderation` | ool-moderation | `moderation_policies`, `moderation_actions`, `content_reports` |
| `support` | ool-support | `tickets`, `ticket_messages`, `escalations` |
| `notification` | ool-notification | `notification_queue`, `notification_preferences`, `push_tokens` |
| `audit` | ool-audit | `audit_events` (append-only), `audit_snapshots` |

### 10.3 Time-Series Data (TimescaleDB)

Tracking data is stored in TimescaleDB hypertables, partitioned by time:

```sql
CREATE TABLE tracking.tracking_points (
    id          BIGINT GENERATED ALWAYS AS IDENTITY,
    session_id  UUID NOT NULL,
    activity_id UUID NOT NULL,
    user_id     UUID NOT NULL,
    timestamp   TIMESTAMPTZ NOT NULL,
    location    GEOMETRY(PointZ, 4326),  -- lon, lat, altitude
    speed       REAL,                     -- m/s
    heading     REAL,                     -- degrees
    accuracy    REAL,                     -- meters
    heart_rate  SMALLINT,
    cadence     SMALLINT,
    power       SMALLINT,                 -- watts
    extra       JSONB,                    -- extensible sensor data
    PRIMARY KEY (timestamp, id)
);

SELECT create_hypertable('tracking.tracking_points', 'timestamp',
    chunk_time_interval => INTERVAL '1 hour');
```

### 10.4 Group Hierarchy (Acyclic Graph, Depth-Limited)

*Depth limits adopted from legacy architecture: soft cap 16, hard cap 255.*

The system supports two storage strategies (adopted from legacy architecture):

**Option A: Materialized Path** (current default — simpler, good for read-heavy)
```sql
CREATE TABLE social.group_hierarchy (
    parent_id   UUID NOT NULL REFERENCES social.groups(id),
    child_id    UUID NOT NULL REFERENCES social.groups(id),
    child_type  TEXT NOT NULL CHECK (child_type IN ('individual', 'community', 'group')),
    depth       SMALLINT NOT NULL CHECK (depth BETWEEN 1 AND 255),
    path        UUID[] NOT NULL,  -- materialized ancestry path for cycle detection
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (parent_id, child_id),
    CONSTRAINT no_self_reference CHECK (parent_id != child_id),
    CONSTRAINT max_depth CHECK (array_length(path, 1) <= 255),
    CONSTRAINT soft_depth_warning CHECK (depth <= 16)  -- advisory; application warns above 16
);
```

**Option B: Closure Table** (adopted from legacy architecture — better for ancestor/descendant queries)
```sql
-- Direct edges (parent-child relationships)
CREATE TABLE social.group_edges (
    parent_id   UUID NOT NULL REFERENCES social.groups(id),
    child_id    UUID NOT NULL REFERENCES social.groups(id),
    child_type  TEXT NOT NULL CHECK (child_type IN ('individual', 'community', 'group')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (parent_id, child_id)
);

-- Closure table (all ancestor-descendant pairs, including self)
CREATE TABLE social.group_closure (
    ancestor_id   UUID NOT NULL REFERENCES social.groups(id),
    descendant_id UUID NOT NULL REFERENCES social.groups(id),
    depth         SMALLINT NOT NULL CHECK (depth BETWEEN 0 AND 255),
    PRIMARY KEY (ancestor_id, descendant_id)
);
-- Enables efficient: "all ancestors of X", "all descendants of X", "is X ancestor of Y?"
```

**Cycle detection and depth enforcement (both options):**
```sql
CREATE OR REPLACE FUNCTION social.check_no_cycles()
RETURNS TRIGGER AS $$
BEGIN
    -- Check for cycles: child must not be an ancestor of parent
    IF EXISTS (
        SELECT 1 FROM social.group_closure
        WHERE ancestor_id = NEW.child_id AND descendant_id = NEW.parent_id
    ) THEN
        RAISE EXCEPTION 'Cycle detected in group hierarchy';
    END IF;
    -- Hard cap at 255 depth
    IF (SELECT MAX(depth) FROM social.group_closure WHERE descendant_id = NEW.parent_id) >= 254 THEN
        RAISE EXCEPTION 'Maximum group nesting depth (255) exceeded';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;
```

**Depth policy:** Soft cap at **16 levels** (application warns when exceeded). Hard cap at **255 levels** (database rejects). Typical real-world hierarchies (Team → Club → League → Federation → Committee) rarely exceed 6-8 levels.

### 10.5 Database Portability

To maintain portability (per requirement #13):

- **Repository pattern** with trait-based abstractions in Rust (`trait ActivityRepository`, `trait UserRepository`, etc.)
- SQL queries use **SQLx** with compile-time checked queries, but wrapped in repository implementations
- PostGIS-specific operations isolated in the `ool-maps` module behind a `trait GeoService`
- TimescaleDB-specific features isolated in `ool-tracking` behind a `trait TimeSeriesStore`
- Migration tool: **sqlx-cli** with per-schema migration directories
- All PostgreSQL extensions are used only in their respective schema owners; the core application logic does not depend on them

---

## 11. Offline Architecture

See [ADR-004](adr/ADR-004-offline-first.md) for detailed rationale.

### 11.1 Strategy Overview

| Feature | Offline Capability | Sync Strategy |
|---------|-------------------|---------------|
| **Activity Designer** | Full creation and editing | CRDT-based merge on sync; conflict → fork |
| **Live Tracking** | Full recording to local storage | Ordered append with server-side dedup |
| **Feed/Forum** | Read cached content | Pull-based refresh on reconnect |
| **Messaging** | Queue outgoing messages | Ordered delivery on reconnect |
| **Maps** | Pre-downloaded vector tiles | Background tile updates |

### 11.2 Client-Side Storage

**Web (Vue PWA):**
- Service Worker for offline page caching (`@vite-pwa/nuxt` + Workbox)
- IndexedDB for structured data (activity definitions, cached feeds)
- OPFS (Origin Private File System) for large files (map tiles, media)

**Mobile (Flutter):**
- SQLite (via `drift` / `sqflite`) for structured data
- Local filesystem for map tiles, media, tracking logs
- Background sync service (platform-native)

### 11.3 Sync Protocol

```
Client                              Server
  │                                    │
  │  POST /sync                        │
  │  {                                 │
  │    client_clock: VectorClock,      │
  │    changes: [                      │
  │      { entity, operation, data,    │
  │        timestamp, client_id }      │
  │    ]                               │
  │  }                                 │
  │ ──────────────────────────────────►│
  │                                    │  Merge changes
  │                                    │  Detect conflicts
  │  200 OK                            │
  │  {                                 │
  │    server_clock: VectorClock,      │
  │    applied: [...],                 │
  │    conflicts: [...],               │
  │    server_changes: [...]           │
  │  }                                 │
  │ ◄──────────────────────────────────│
  │                                    │
  │  Apply server_changes locally      │
  │  Resolve conflicts (auto or UI)    │
  │                                    │
```

**Conflict Resolution:**
- Tracking data: append-only, no conflicts possible (server deduplicates by timestamp + client_id)
- Activity definitions: Last-Writer-Wins with client notification; user can review and merge
- Messages: ordered by client timestamp, server assigns canonical ordering
- Activity Designer: CRDT for concurrent edits; structural conflicts create a fork for user resolution

---

## 12. Security & Authentication

### 12.1 Authentication (AuthN)

**Minimum MFA stack: Email + Password + TOTP**

```
┌─────────────────────────────────────────────────────────┐
│                  Authentication Flow                     │
│                                                          │
│  1. Registration                                         │
│     Email + Password (Argon2id hash) → Verification      │
│     email → TOTP setup (QR code for authenticator app)   │
│                                                          │
│  2. Login                                                │
│     Email + Password → TOTP challenge → JWT issued       │
│                                                          │
│  3. Session Management                                   │
│     Short-lived access token (15min) + refresh token     │
│     (7 days, rotated on use)                             │
│     Stored in HttpOnly secure cookies (web)              │
│     Secure storage (mobile)                              │
│                                                          │
│  4. Token Structure (JWT)                                │
│     { sub, roles, permissions, exp, jti }                │
│     Signed with Ed25519 (fast verification)              │
└─────────────────────────────────────────────────────────┘
```

### 12.2 Authorization (AuthZ) — Scenario-Based ABAC Policy Engine

*Upgraded from RBAC to ABAC (Attribute-Based Access Control) based on legacy architecture, which better fits the scenario-based requirements.*

**Five system-level roles:**

| Role | Scope | Capabilities |
|------|-------|-------------|
| **Individual** | Global | Register, post, participate in activities, create activities |
| **Owner** | Per community/group | Add/remove members, manage settings, appoint moderators |
| **Moderator** | Per community/group (delegated) | Content management, user warnings, delegated owner powers |
| **Oracle** | Per activity | Submit structured data messages to activities |
| **TechSupport** | Global | Full system management, user management, escalation handling |

**Activity-level roles** (defined in Activity Designer):
- Not system permissions — purely protocol roles (athlete, coach, judge, etc.)
- Stored in activity instance participant records
- A single user can have different roles in different activities
- **Important separation (from legacy):** roles inside an Activity protocol do **not** grant system privileges

**ABAC Policy Engine (`ool-iam` module):**
- Policies are evaluated as `can(subject, action, resource, context)` predicates
- **Subject attributes:** system role, community memberships, group ownerships, activity participations, account age
- **Resource attributes:** resource type, owner, community, visibility, state
- **Context attributes:** community moderation policy, activity policy, time of day, IP geolocation
- Scenarios encode complex rules: "Owner can remove a member unless the member is also an owner of a parent group"
- Implemented as a dedicated policy engine (`ool-iam`) in Rust with rules stored in database
- Cache frequently evaluated policies in Redis
- All privileged actions are appended to the **audit log** (`ool-audit`)

### 12.3 Device Binding & Session Security

*Adopted from legacy architecture.*

- **Device fingerprinting:** each session is bound to a device ID (hardware fingerprint on mobile, browser fingerprint on web)
- **Anomaly detection hooks:** unusual login location, new device, concurrent sessions from different IPs trigger re-authentication or notification
- **Session management:** short-lived access token (15min) + refresh token (7 days, rotated on use, bound to device)
- Stored in HttpOnly secure cookies (web), secure storage (mobile)

### 12.4 Security Hardening

| Layer | Measure |
|-------|---------|
| Edge | **CDN + WAF** (Web Application Firewall) at edge for DDoS protection and common attack filtering |
| Transport | TLS 1.3 everywhere, HSTS |
| API | Rate limiting (per-user, per-IP, per-device, per-activity), request size limits |
| Input | Validation at gateway + service level, parameterized queries |
| Secrets | HashiCorp Vault or SOPS for secret management |
| Tokens | JWT with short expiry, jti-based revocation list in Redis, device-bound |
| Passwords | Argon2id with per-user salt |
| TOTP | RFC 6238, backup codes, rate-limited verification attempts |
| Content | CSP headers, XSS sanitization, SSRF protection on media uploads |
| Dependencies | Pinned Rust (Cargo), Python (uv), and npm dependencies with automated fmt/lint/type/test gates in CI; selected audits (for example `cargo audit`, `npm audit --audit-level=critical`) where practical |
| **Audit** | **Append-only audit/event log** (`ool-audit`) for all privileged actions, moderation decisions, and security events; tamper-evident; retained for compliance |

---

## 13. Moderation Architecture

### 13.1 Three-Tier Moderation

```
┌──────────────────────────────────────────────────────────────┐
│                    Moderation Pipeline                         │
│                                                               │
│  Content Created ──► Pre-screen ──► Published ──► Post-report │
│                                                               │
│  ┌────────────────────────────────────────────────────────┐   │
│  │  Tier 1: Community Moderation                           │   │
│  │  - Owner/Moderator actions within their community/group │   │
│  │  - Community-defined moderation policy                  │   │
│  │  - Optional: paid MCP AI moderator (per community)      │   │
│  └────────────────────────────────────────────────────────┘   │
│                         ▼ escalation                          │
│  ┌────────────────────────────────────────────────────────┐   │
│  │  Tier 2: Platform Moderation                            │   │
│  │  - Conflict resolution between users/communities        │   │
│  │  - Inappropriate content removal (platform-wide rules)  │   │
│  │  - Automated: rule-based + MCP AI (global compliance)   │   │
│  └────────────────────────────────────────────────────────┘   │
│                         ▼ escalation                          │
│  ┌────────────────────────────────────────────────────────┐   │
│  │  Tier 3: Technical Support                              │   │
│  │  - Technical problem resolution                         │   │
│  │  - Account-level actions (suspension, ban)              │   │
│  │  - Legal/compliance responses                           │   │
│  └────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────┘
```

### 13.2 MCP Moderation Integration

```
┌──────────────────────────────────────────────────────────┐
│                MCP Moderation Service                      │
│                                                           │
│  ┌─────────────────────────────────────────────────────┐  │
│  │  Global Proactive Moderation                         │  │
│  │  - New users: first 100 messages auto-screened       │  │
│  │  - Reported users: auto-screening re-enabled         │  │
│  │  - Rules: no discrimination, no insults              │  │
│  └─────────────────────────────────────────────────────┘  │
│                                                           │
│  ┌─────────────────────────────────────────────────────┐  │
│  │  Community MCP Moderation (Paid Feature)             │  │
│  │  - Enabled per-community by owner                    │  │
│  │  - Runs under community's moderation policy          │  │
│  │  - Policy defined in community settings              │  │
│  │  - Allows local compliance rules                     │  │
│  └─────────────────────────────────────────────────────┘  │
│                                                           │
│  ┌─────────────────────────────────────────────────────┐  │
│  │  External Moderation API                             │  │
│  │  - Backend endpoint for authority requests            │  │
│  │  - Audit log for all external moderation actions      │  │
│  │  - Requires TechSupport-level authentication         │  │
│  └─────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────┘
```

---

## 14. Integration Architecture

### 14.1 Plugin System

```
┌────────────────────────────────────────────────────────┐
│                  Plugin Architecture                    │
│                                                         │
│  ┌──────────────┐                                       │
│  │ Plugin       │  Every plugin implements:              │
│  │ Registry     │  - manifest.json (capabilities, auth)  │
│  │              │  - REST or gRPC interface               │
│  └──────┬───────┘  - Health check endpoint               │
│         │                                                │
│  ┌──────▼───────┐  ┌──────────┐  ┌──────────────────┐   │
│  │ Plugin       │  │ Strava   │  │ Coach Plugin     │   │
│  │ Gateway      │──│ Importer │  │ (3rd party)      │   │
│  │ (auth, rate  │  └──────────┘  └──────────────────┘   │
│  │  limit,      │  ┌──────────┐  ┌──────────────────┐   │
│  │  circuit     │──│ Weather  │  │ Sensor Bridge    │   │
│  │  breaker)    │  │ Oracle   │  │ (BLE/ANT+)       │   │
│  └──────────────┘  └──────────┘  └──────────────────┘   │
└────────────────────────────────────────────────────────┘
```

### 14.2 Strava Integration

- **Direction:** Import-only (Strava → Oolimpica)
- **Method:** Strava API v3 (OAuth2 authorization)
- **Data:** Activity summaries, GPS tracks, heart rate streams
- **Mapping:** Strava activity → Oolimpica tracking session attached to an Activity Instance
- **Sync:** User-initiated import or background periodic sync

### 14.3 Oracle Interface

Oracles are a first-class integration mechanism:

```
Oracle (User or External Service)
    │
    │  POST /api/v1/oracle/{activity_id}/message
    │  Authorization: Bearer <oracle_token>
    │  Content-Type: application/json
    │  {
    │    "schema_version": "1.0",
    │    "message_type": "score_update",
    │    "timestamp": "2026-06-15T14:32:00Z",
    │    "data": {
    │      "participant_id": "uuid",
    │      "style_score": 8.5
    │    },
    │    "signature": "..." // future: cryptographic
    │  }
    │
    ▼
┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│   Validate   │────►│   Process    │────►│   Scoring    │
│   Schema     │     │   Store      │     │   Engine     │
└──────────────┘     └──────────────┘     └──────────────┘
```

---

## 15. Social & Group Hierarchy

### 15.1 Hierarchy Model

```
                    ┌───────────────────────┐
                    │  Multi-Level Group    │  (max depth: 16)
                    │  e.g., "FIFA"         │
                    └───────────┬───────────┘
                                │ contains
                    ┌───────────▼───────────┐
                    │  Multi-Level Group    │
                    │  e.g., "UEFA"         │
                    └───────────┬───────────┘
                                │ contains
                    ┌───────────▼───────────┐
                    │  Multi-Level Group    │
                    │  e.g., "Premier League"│
                    └───────────┬───────────┘
                                │ contains
                    ┌───────────▼───────────┐
                    │     Community          │  (flat, contains only individuals)
                    │  e.g., "Arsenal FC"    │
                    └───────────┬───────────┘
                                │ members
                    ┌───────────▼───────────┐
                    │      Individuals       │
                    │  Players, Coaches,     │
                    │  Staff                 │
                    └───────────────────────┘
```

### 15.2 Membership Rules

- **Community**: only individuals can be members
- **Group**: can contain individuals, communities, and other groups
- **Peer-to-peer group**: a special group type that cannot contain other communities (flat)
- **Cycle prevention**: enforced via materialized path array with trigger-based validation
- **Ownership**: creator becomes owner; ownership is transferable
- **Moderators**: appointed by owner with delegated subset of permissions

### 15.3 Feed Aggregation

Feed generation uses **fan-out-on-write** for communities/groups under 10K members, and **fan-out-on-read** for larger entities:

```
Publication Created
    │
    ├── Small group (<10K members): Write to each member's feed inbox
    │   (async via NATS, denormalized in Redis sorted sets)
    │
    └── Large group (≥10K members): Store in group's feed
        (reader merges group feeds at query time)
```

---

## 16. Support System

### 16.1 Three-Level Support

| Level | Staff | Tools | Scope |
|-------|-------|-------|-------|
| **L1** | Community moderators | Community admin panel | Within own community/group |
| **L2** | Platform moderators + AI | Moderation dashboard, MCP tools | Platform-wide content and conflicts |
| **L3** | Technical support engineers | Full admin panel, database access, logs | System-level issues, account actions |

### 16.2 Support UI

A **separate Vue application** (`support-ui`) with:
- Ticket management (creation, assignment, escalation, resolution)
- User lookup and profile management
- Content review queue
- Activity management (pause, cancel, override results)
- System health dashboards
- Audit log viewer
- MCP moderation control panel

---

## 17. Infrastructure & Deployment

### 17.1 Containerized Deployment

```
┌──────────────────────────────────────────────────────────────────┐
│                     Kubernetes Cluster                            │
│                                                                   │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐   │
│  │  Ingress    │  │  Gateway    │  │  Monolith (Rust)        │   │
│  │  (nginx /   │──│  Pods ×3   │──│  Pods ×3-10 (HPA)       │   │
│  │  Traefik)   │  │  (WS+HTTP) │  │                         │   │
│  └─────────────┘  └─────────────┘  └─────────────────────────┘   │
│                                                                   │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐   │
│  │  Analytics  │  │  DSL        │  │  Moderation (Python)    │   │
│  │  (Python)   │  │  Runtime    │  │  Pod ×1-3               │   │
│  │  Pod ×1-3   │  │  (Python)   │  │                         │   │
│  │             │  │  Pod ×1-3   │  │                         │   │
│  └─────────────┘  └─────────────┘  └─────────────────────────┘   │
│                                                                   │
│  ┌──────────────────────────────────────────────────────────┐     │
│  │  Stateful Services                                        │     │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌─────────────┐  │     │
│  │  │PostgreSQL│ │  Redis   │ │   NATS   │ │ Meilisearch │  │     │
│  │  │ Primary+ │ │ Cluster  │ │ Cluster  │ │   ×1-3      │  │     │
│  │  │ Replica  │ │   ×3     │ │   ×3     │ │             │  │     │
│  │  └──────────┘ └──────────┘ └──────────┘ └─────────────┘  │     │
│  └──────────────────────────────────────────────────────────┘     │
│                                                                   │
│  ┌──────────────────────────────────────────────────────────┐     │
│  │  Observability                                            │     │
│  │  ┌──────────────┐ ┌───────────┐ ┌─────────────────────┐  │     │
│  │  │  Prometheus   │ │  Grafana  │ │  Loki (logs)        │  │     │
│  │  └──────────────┘ └───────────┘ └─────────────────────┘  │     │
│  │  ┌──────────────┐ ┌───────────────────────────────────┐  │     │
│  │  │Jaeger (trace)│ │  Alertmanager                     │  │     │
│  │  └──────────────┘ └───────────────────────────────────┘  │     │
│  └──────────────────────────────────────────────────────────┘     │
└──────────────────────────────────────────────────────────────────┘
    │
    │  S3-Compatible Object Storage (MinIO or cloud provider)
    │  CDN (Cloudflare / Bunny.net for static + media)
```

### 17.2 Startup-Friendly Sizing (Phase 1)

| Component | Instances | Resources (each) | Estimated Cost/mo |
|-----------|-----------|-------------------|--------------------|
| Gateway | 3 | 2 vCPU, 4GB RAM | $90 |
| Rust Monolith | 3-5 | 4 vCPU, 8GB RAM | $200-350 |
| Python Sidecars | 3 | 2 vCPU, 4GB RAM | $90 |
| PostgreSQL | 1 primary + 1 replica | 4 vCPU, 16GB RAM, 500GB SSD | $300 |
| Redis | 3 | 2 vCPU, 8GB RAM | $150 |
| NATS | 3 | 1 vCPU, 2GB RAM | $45 |
| Meilisearch | 1 | 2 vCPU, 8GB RAM | $50 |
| MinIO | 1 | 2 vCPU, 4GB RAM, 2TB HDD | $60 |
| Observability | 1 | 4 vCPU, 16GB RAM | $100 |
| **Total** | | | **~$1,100-1,300/mo** |

Using a single cloud provider (Hetzner, OVH, or DigitalOcean) for cost efficiency.

---

## 18. Scalability Strategy

### 18.1 Scaling Axes

| Axis | Strategy |
|------|----------|
| **Compute** | Horizontal pod autoscaling (HPA) based on CPU/memory/connection count |
| **Database reads** | Read replicas + Redis caching (materialized feeds, leaderboards) |
| **Database writes** | Table partitioning (TimescaleDB), connection pooling (PgBouncer) |
| **WebSocket connections** | Add gateway instances (50K connections each) |
| **Real-time messaging** | NATS cluster scaling; shard by activity_id |
| **Storage** | S3 object storage scales independently; PostgreSQL TOAST for large JSON |
| **Search** | Meilisearch sharding; eventually Elasticsearch if needed |
| **Geographic distribution** | CDN for static/media; later: multi-region with CockroachDB or Citus |

### 18.2 Hot Path Optimization

The hottest paths in the system:

1. **Tracking data ingestion** (~1M writes/sec at peak)
   - Batch inserts to TimescaleDB (bulk COPY)
   - In-memory aggregation before persistence
   - Partition by time (1-hour chunks)

2. **Real-time fanout** (~1M subscribers)
   - NATS subject-based routing (activity-scoped)
   - Gateway-level message deduplication
   - Client-side throttling (max 10 updates/sec per subscription)

3. **Feed queries** (~100K reads/sec)
   - Redis sorted sets for recent feed items
   - PostgreSQL for historical feed (paginated)
   - CDN caching for public profiles/activities

### 18.3 Growth Milestones

| Users | Architecture | Key Changes |
|-------|-------------|-------------|
| 0–100K | Modular Monolith | Single cluster, vertical scaling |
| 100K–500K | Partial extraction | Tracking + Messaging as separate services |
| 500K–2M | Full microservices | Service mesh, multi-replica PostgreSQL |
| 2M–10M | Multi-region | Geographic distribution, CockroachDB evaluation |
| 10M+ | Global | Multi-datacenter, edge computing, sharded everything |

---

## 19. Technology Stack Summary

### Backend

| Technology | Purpose | Justification |
|-----------|---------|---------------|
| **Rust** (tokio, axum) | Core services, gateway, real-time | Performance, memory safety, async I/O |
| **Python** (FastAPI) | Analytics, DSL, moderation, coaching | ML ecosystem, rapid prototyping, Starlark native support |
| **PostgreSQL 16+** | Primary database | ACID, PostGIS, TimescaleDB, mature ecosystem |
| **PostGIS** | Geospatial queries | Industry standard for geospatial |
| **TimescaleDB** | Time-series data | Tracking data at scale, built on PostgreSQL |
| **Redis 7+** | Cache, sessions, pub/sub, rate limiting | Speed, data structures, cluster support |
| **NATS** | Inter-service messaging, real-time events | Lightweight, fast, JetStream for durability |
| **Meilisearch** | Full-text search | Fast, easy to operate, typo-tolerant |
| **MinIO** | Object storage (S3-compatible) | Self-hosted, cost-effective |
| **Starlark** (starlark-rust) | Activity DSL | Sandboxed, deterministic, Python-like syntax |

### Frontend

| Technology | Purpose | Justification |
|-----------|---------|---------------|
| **Vue 3** (Nuxt 4) | Web application + PWA | Mature ecosystem, excellent DX, improved type safety, and stable SSR/PWA support |
| **MapLibre GL JS** | Web map rendering | Open-source Mapbox GL fork, vector tiles (via vue-maplibre-gl) |
| **Flutter** | Mobile (Android + iOS) | Single codebase, native performance, offline support |
| **flutter_map** | Mobile map rendering | Flutter-native, OSM support |

### Infrastructure

| Technology | Purpose |
|-----------|---------|
| **Kubernetes** (k3s for startup) | Container orchestration |
| **Docker** | Containerization |
| **Terraform** | Infrastructure as code |
| **GitHub Actions** | CI/CD |
| **Prometheus + Grafana** | Metrics and dashboards |
| **Loki** | Log aggregation |
| **Jaeger** | Distributed tracing |

### Communication Protocols

| Protocol | Use Case |
|----------|----------|
| **HTTP/2 + REST** | Public API, CRUD operations |
| **WebSocket** | Live tracking, real-time messaging, notifications |
| **gRPC** | Rust ↔ Python inter-service communication |
| **NATS protocol** | Internal event bus |
| **protobuf** | Serialization for gRPC and NATS messages |

---

## 20. Project Structure

```
oolimpica/
├── docs/
│   ├── ARCHITECTURE.md          # This document
│   ├── adr/                     # Architecture Decision Records
│   │   ├── ADR-001-modular-monolith.md
│   │   ├── ADR-002-dsl-starlark.md
│   │   ├── ADR-003-realtime-architecture.md
│   │   └── ADR-004-offline-first.md
│   └── diagrams/                # C4 and other architecture diagrams
│       └── c4-context.md
│
├── backend/
│   ├── Cargo.toml               # Rust workspace root
│   ├── gateway/                 # ool-gateway (API gateway)
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── monolith/                # ool-core (modular monolith binary)
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── modules/                 # Rust library crates (one per module)
│   │   ├── ool-activity/
│   │   ├── ool-designer/
│   │   ├── ool-tracking/
│   │   ├── ool-scoring/
│   │   ├── ool-social/
│   │   ├── ool-feed/
│   │   ├── ool-forum/
│   │   ├── ool-messaging/
│   │   ├── ool-auth/
│   │   ├── ool-media/
│   │   ├── ool-maps/
│   │   ├── ool-oracle/
│   │   ├── ool-notification/
│   │   └── ool-support/
│   ├── shared/                  # Shared Rust libraries
│   │   ├── ool-domain/          # Core domain types
│   │   ├── ool-events/          # Domain event definitions
│   │   ├── ool-db/              # Database abstractions
│   │   └── ool-common/          # Utilities, error handling
│   └── migrations/              # SQL migrations (per-schema dirs)
│       ├── auth/
│       ├── activity/
│       ├── tracking/
│       └── ...
│
├── services/                    # Python services
│   ├── pyproject.toml           # Python workspace (uv/poetry)
│   ├── analytics/               # ool-analytics
│   ├── dsl-runtime/             # Starlark DSL execution service
│   ├── moderation/              # MCP moderation service
│   ├── coach/                   # AI coaching service
│   ├── integration/             # External integrations (Strava)
│   └── shared/                  # Shared Python packages
│       ├── proto/               # Generated protobuf stubs
│       └── common/              # Shared utilities
│
├── proto/                       # Protobuf/gRPC definitions
│   ├── activity.proto
│   ├── tracking.proto
│   ├── scoring.proto
│   ├── oracle.proto
│   └── ...
│
├── dsl/                         # Activity DSL
│   ├── stdlib/                  # Starlark standard library
│   │   ├── activity.star
│   │   ├── scoring.star
│   │   ├── geofence.star
│   │   └── oracle.star
│   ├── presets/                 # Built-in activity presets (Starlark)
│   │   ├── individual_bike_ride.star
│   │   ├── jumping_rope.star
│   │   ├── mountain_bike_competition.star
│   │   └── ...
│   └── examples/                # Example custom activities
│
├── frontend/
│   ├── web/                     # Nuxt 4 web application
│   │   ├── package.json
│   │   ├── nuxt.config.ts
│   │   ├── app.vue
│   │   ├── pages/               # Nuxt file-based routing
│   │   ├── components/          # Vue components
│   │   ├── composables/         # Vue composables (useAuth, useTracking, etc.)
│   │   ├── stores/              # Pinia stores
│   │   ├── plugins/             # Nuxt plugins (API client, maps, etc.)
│   │   ├── middleware/          # Route middleware (auth guards)
│   │   ├── layouts/             # App layouts (default, dashboard, auth)
│   │   ├── assets/              # Static assets, SCSS
│   │   ├── server/              # Nuxt server routes (SSR)
│   │   └── public/
│   └── support-ui/              # Technical support dashboard (Nuxt-based)
│       ├── package.json
│       └── nuxt.config.ts
│
├── mobile/
│   └── flutter/                 # Flutter mobile application
│       ├── pubspec.yaml
│       ├── lib/
│       │   ├── core/            # Core abstractions
│       │   ├── features/        # Feature modules
│       │   │   ├── auth/
│       │   │   ├── tracking/
│       │   │   ├── designer/
│       │   │   ├── social/
│       │   │   ├── maps/
│       │   │   └── ...
│       │   ├── data/            # Data layer (repositories, local DB)
│       │   └── services/        # Background services
│       └── test/
│
├── infra/
│   ├── docker/
│   │   ├── Dockerfile.gateway
│   │   ├── Dockerfile.monolith
│   │   ├── Dockerfile.python
│   │   └── docker-compose.yml   # Local development
│   ├── k8s/                     # Kubernetes manifests
│   │   ├── base/
│   │   └── overlays/
│   │       ├── dev/
│   │       ├── staging/
│   │       └── production/
│   └── terraform/               # Infrastructure provisioning
│
├── tests/
│   ├── integration/             # Cross-module integration tests
│   ├── e2e/                     # End-to-end tests (Playwright)
│   └── load/                    # Load testing (k6)
│
├── .github/
│   └── workflows/               # CI/CD pipelines
│
├── README.md
└── Makefile                     # Common development commands
```

---

## 21. MVP Build Order

*Adopted from legacy architecture. A clear, prioritized implementation sequence.*

| Phase | Scope | Deliverables |
|-------|-------|-------------|
| **Sprint 1-2** | **Auth + Foundation** | User registration, email + password + TOTP MFA, JWT sessions with device binding, baseline ABAC policies, audit log infrastructure |
| **Sprint 3-5** | **Activity Designer (Wizard + Visual) → IR** | Activity IR format and compiler, wizard interface, visual editor (basic), preset library, IR validation pipeline, Starlark DSL scaffolded |
| **Sprint 6-8** | **Live Tracking** | Smartphone GPS tracking, GPX/FIT/TCX file upload, offline capture and sync, route support (PostGIS), Realtime Gateway with WebSocket |
| **Sprint 9-10** | **Scoring + Events** | Deterministic scoring over event log, basic leaderboards, NATS JetStream event bus, oracle message ingestion |
| **Sprint 11-12** | **Social + Groups** | Communities and groups (with hierarchy enforcement), posting activity results to feeds, basic forum |
| **Sprint 13-14** | **Moderation + Support** | L1/L2 moderation basics, support ticketing, audit log integration, MCP moderation connector stub |

**Key principle:** Each phase produces a usable increment. The first four phases deliver the two killer modes (Activity Designer + Live Tracking) with auth and scoring.

See [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) for the detailed sprint-by-sprint breakdown with tasks, dependencies, team allocation, and risk register.

---

## 22. Key ADRs

Architecture Decision Records are maintained in `docs/adr/`. Key decisions:

| ADR | Title | Status |
|-----|-------|--------|
| [ADR-001](adr/ADR-001-modular-monolith.md) | Modular Monolith with Phased Microservice Extraction | Proposed |
| [ADR-002](adr/ADR-002-dsl-starlark.md) | Starlark as Activity Designer DSL | Proposed |
| [ADR-003](adr/ADR-003-realtime-architecture.md) | WebSocket + NATS for Real-Time Communication | Proposed |
| [ADR-004](adr/ADR-004-offline-first.md) | Offline-First with CRDT Sync Protocol | Proposed |
| [ADR-005](adr/ADR-005-rust-over-cpp.md) | Rust as Primary Backend Language (vs. C++ and Alternatives) | Proposed |
| [ADR-006](adr/ADR-006-activity-ir.md) | Activity IR as Deterministic Intermediate Representation | Proposed |

---

## Appendix A: Glossary

| Term | Definition |
|------|-----------|
| **Activity** | Any workout or competition — the core entity, analogous to a smart contract |
| **Activity Definition** | The blueprint/template for an activity, created in the Designer |
| **Activity IR** | The deterministic intermediate representation compiled from any designer interface; the single artifact that the runtime executes |
| **Activity Instance** | A live execution of an Activity Definition (running the compiled IR) |
| **Preset** | A built-in Activity Definition template (e.g., "Individual Bike Ride") |
| **Oracle** | A user or external service that provides structured data to activities |
| **Community** | A flat group of individuals (e.g., a sports team) |
| **Group** | A hierarchical container that can include individuals, communities, and other groups |
| **DSL** | Domain-Specific Language (Starlark) for programmatic activity definition |
| **MCP** | Model Context Protocol — standard for AI model integration |
| **ABAC** | Attribute-Based Access Control — policy engine evaluating subject/action/resource/context attributes |
| **Control Plane** | Modules handling CRUD operations (auth, activity, social, designer) |
| **Realtime Plane** | Modules handling high-throughput streaming (tracking, messaging, scoring) |
| **Closure Table** | Database pattern for storing hierarchical data with efficient ancestor/descendant queries |

## Appendix B: Non-Functional Requirements Summary

| Requirement | Target |
|------------|--------|
| Concurrent real-time users | 1,000,000 |
| Update latency (p95) | < 1 second |
| Offline support | Full for Designer + Tracking |
| Authentication | Email + Password + TOTP (MFA) + device binding |
| Authorization | ABAC policy engine (scenario-based) |
| Group nesting depth | Soft cap 16, hard cap 255; guaranteed acyclic |
| System roles | 5 (Individual, Owner, Moderator, Oracle, TechSupport) |
| Activity execution | Deterministic IR; scoring via event log replay |
| Database | PostgreSQL (portable) |
| Audit trail | Append-only event log for all privileged actions |
| Initial infrastructure budget | ~$1,300/month |
| Development discipline | Test-Driven Development (Red-Green-Refactor) |
| Test coverage — business logic | ≥ 90% line coverage |
| Test coverage — repositories | ≥ 80% line coverage |
| Test coverage — overall per crate | ≥ 80% line coverage |
| Scoring determinism | Property-tested with 10K+ iterations |
