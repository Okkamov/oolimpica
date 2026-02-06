# ADR-004: Offline-First with CRDT-Inspired Sync Protocol

**Status:** Proposed  
**Date:** 2026-02-06  
**Deciders:** Architecture Team  

## Context

Two of Oolimpica's most critical features must work fully offline:

1. **Activity Designer** — users must be able to create and edit activities without internet (e.g., designing a mountain competition while on the mountain)
2. **Live Tracking** — recording GPS data, sensor telemetry, and activity progress when connectivity is unavailable (tunnels, remote areas, poor signal)

Additionally, other features should gracefully degrade offline:
- Feed and forum content should be readable from cache
- Messages should queue for delivery when connectivity returns
- Map tiles must be available for offline use

### Challenges

- **Concurrent edits:** Two users editing the same activity offline could create conflicts
- **Tracking data ordering:** Data recorded offline must be correctly sequenced when synced
- **Bandwidth adaptation:** Sync must work over slow connections (2G, satellite)
- **Data integrity:** No data loss, even under adverse conditions

## Decision

We will implement an **offline-first architecture** using:

1. **Local-first storage** on the client (SQLite for mobile, IndexedDB/OPFS for web)
2. **CRDT-inspired conflict resolution** for Activity Designer edits
3. **Append-only log with server-side deduplication** for tracking data
4. **Delta-based incremental sync** that adapts to available bandwidth
5. **Vector clocks** for causal ordering of events across clients

### Offline Storage Architecture

#### Mobile (Flutter)

```
┌────────────────────────────────────────────────────┐
│                Flutter App                          │
│                                                     │
│  ┌──────────────┐  ┌─────────────────────────────┐  │
│  │  Drift ORM   │  │    Local File Storage        │  │
│  │  (SQLite)    │  │                               │  │
│  │              │  │  ├── tracking/                 │  │
│  │  Tables:     │  │  │   └── session_{id}.bin     │  │
│  │  - activities│  │  ├── maps/                     │  │
│  │  - tracking  │  │  │   └── tiles/{z}/{x}/{y}    │  │
│  │  - messages  │  │  ├── media/                    │  │
│  │  - feed_cache│  │  │   └── {id}.{ext}           │  │
│  │  - sync_queue│  │  └── dsl/                      │  │
│  │  - conflicts │  │      └── {activity_id}.star    │  │
│  └──────────────┘  └─────────────────────────────┘  │
│                                                     │
│  ┌──────────────────────────────────────────────┐   │
│  │              Sync Manager                     │   │
│  │  - Connectivity monitor                       │   │
│  │  - Background sync (platform WorkManager)     │   │
│  │  - Delta computation                          │   │
│  │  - Conflict detection & resolution            │   │
│  │  - Bandwidth estimation & adaptive batching   │   │
│  └──────────────────────────────────────────────┘   │
└────────────────────────────────────────────────────┘
```

#### Web (Svelte PWA)

```
┌─────────────────────────────────────────────────────┐
│                 Svelte PWA                            │
│                                                      │
│  ┌─────────────────────────────┐                     │
│  │  Service Worker              │                     │
│  │  - Page caching (Workbox)    │                     │
│  │  - Background sync API       │                     │
│  │  - Push notification handler │                     │
│  └─────────────────────────────┘                     │
│                                                      │
│  ┌──────────────┐  ┌────────────────────────────┐    │
│  │  IndexedDB   │  │  OPFS (Origin Private FS)  │    │
│  │  (idb-keyval)│  │  - Large tracking files     │    │
│  │              │  │  - Offline map tiles         │    │
│  │  Stores:     │  │  - Media cache               │    │
│  │  - activities│  └────────────────────────────┘    │
│  │  - messages  │                                    │
│  │  - feed_cache│                                    │
│  │  - sync_queue│                                    │
│  └──────────────┘                                    │
└─────────────────────────────────────────────────────┘
```

### Sync Protocol

#### Phase 1: Handshake

```
Client                              Server
  │                                    │
  │  POST /api/v1/sync/handshake       │
  │  {                                 │
  │    client_id: "device-uuid",       │
  │    client_clock: {                 │
  │      "device-uuid": 42,           │
  │      "other-device": 38           │
  │    },                              │
  │    capabilities: {                 │
  │      bandwidth_kbps: 150,          │
  │      battery_pct: 62               │
  │    }                               │
  │  }                                 │
  │ ────────────────────────────────►  │
  │                                    │
  │  200 OK                            │
  │  {                                 │
  │    sync_session: "sess-id",        │
  │    server_clock: {...},            │
  │    max_batch_size: 500,            │
  │    compression: "zstd"             │
  │  }                                 │
  │ ◄────────────────────────────────  │
```

#### Phase 2: Push Changes (Client → Server)

```
Client                              Server
  │                                    │
  │  POST /api/v1/sync/push            │
  │  Content-Encoding: zstd            │
  │  {                                 │
  │    session: "sess-id",             │
  │    changes: [                      │
  │      {                             │
  │        entity: "activity",         │
  │        id: "uuid",                 │
  │        operation: "update",        │
  │        field_changes: {            │
  │          "name": {                 │
  │            old: "Race v1",         │
  │            new: "Race v2",         │
  │            clock: 43               │
  │          }                         │
  │        },                          │
  │        client_ts: "2026-02-06..."  │
  │      }                             │
  │    ]                               │
  │  }                                 │
  │ ────────────────────────────────►  │
  │                                    │
  │  200 OK                            │
  │  {                                 │
  │    accepted: ["uuid-1", ...],      │
  │    conflicts: [                    │
  │      {                             │
  │        id: "uuid-2",              │
  │        field: "name",             │
  │        server_value: "Race v3",   │
  │        client_value: "Race v2",   │
  │        resolution: "server_wins"  │
  │      }                             │
  │    ]                               │
  │  }                                 │
  │ ◄────────────────────────────────  │
```

#### Phase 3: Pull Changes (Server → Client)

```
Client                              Server
  │                                    │
  │  POST /api/v1/sync/pull            │
  │  {                                 │
  │    session: "sess-id",             │
  │    last_server_clock: {...},       │
  │    entities: ["activity", "feed"]  │
  │  }                                 │
  │ ────────────────────────────────►  │
  │                                    │
  │  200 OK (streaming)                │
  │  {                                 │
  │    changes: [...],                 │
  │    server_clock: {...},            │
  │    has_more: false                 │
  │  }                                 │
  │ ◄────────────────────────────────  │
```

### Conflict Resolution Strategies

| Data Type | Strategy | Rationale |
|-----------|----------|-----------|
| **Tracking data** | Append-only, server dedup by (session_id, timestamp, client_id) | No conflicts possible; data is immutable once recorded |
| **Activity Definition (fields)** | Last-Writer-Wins per field (LWW register) | Simple, predictable; fine-grained per-field resolution |
| **Activity Definition (structure)** | Fork on structural conflict; user merges | Structural changes (e.g., adding/removing roles) are too complex for auto-merge |
| **Messages** | Client timestamp ordering; server assigns canonical sequence | Messages are append-only; ordering is sufficient |
| **Feed/Forum posts** | Server-authoritative; client submits, server assigns IDs | Posts are created, not concurrently edited |

### Bandwidth Adaptation

The sync manager adapts to network conditions:

| Bandwidth | Strategy |
|-----------|----------|
| **Offline** | Queue all changes locally |
| **Slow (< 100 kbps)** | Sync tracking data only (compressed); defer media, feed |
| **Medium (100 kbps – 1 Mbps)** | Sync tracking + activities + messages; defer media |
| **Fast (> 1 Mbps)** | Full sync including media uploads |

### Offline Map Tiles

- **Format:** PMTiles (single-file tile archive) or MBTiles (SQLite-based)
- **Pre-download:** User selects a region in the app → vector tiles are downloaded as a single file
- **Size estimate:** ~50MB per 100km² area at useful zoom levels (z0–z16)
- **Rendering:** MapLibre GL JS (web) and flutter_map (mobile) both support offline tile sources
- **Update:** Background delta updates when connected

## Consequences

### Positive

- **Uninterrupted experience** — users can design activities and record training anywhere
- **Data safety** — local storage prevents data loss from connectivity issues
- **Works on slow connections** — adaptive sync uses whatever bandwidth is available
- **Simple conflict model** — LWW per field handles 95% of cases; fork for the rest

### Negative

- **Storage requirements** — offline map tiles and tracking data consume device storage
- **Sync complexity** — vector clocks, conflict detection, and resolution add significant code
- **Eventual consistency** — users may see stale data until sync completes
- **Testing difficulty** — offline scenarios are hard to test exhaustively
- **PWA limitations** — Service Worker and IndexedDB have browser-specific quirks

### Risks & Mitigations

| Risk | Mitigation |
|------|-----------|
| Device storage full | Monitor usage; warn user; prioritize recent data; offer cleanup |
| Sync takes too long | Prioritize by entity importance; show sync progress UI |
| Conflict confuses user | Clear conflict resolution UI; auto-resolve simple cases; explain in plain language |
| Data corruption in local DB | WAL mode for SQLite; periodic integrity checks; backup before sync |

## Alternatives Considered

### 1. Online-Only with Retry Queue
- **Rejected because:** Completely unusable in areas without connectivity (mountains, tunnels, rural); violates core requirement

### 2. Full CRDT (Automerge / Yjs)
- **Pros:** Mathematically guaranteed conflict-free merging
- **Rejected because:** High storage overhead (full operation history); complex to implement for structured data like Activity Definitions; overkill for tracking data (which is append-only)

### 3. Git-like Branching Model
- **Pros:** Familiar merge/rebase semantics
- **Rejected because:** Too complex for non-technical users; merge conflicts would be incomprehensible

### 4. Firebase / Cloud-based Sync
- **Rejected because:** Vendor lock-in; limited control over conflict resolution; cost unpredictable at scale; not compatible with PostgreSQL backend

## References

- [Local-first software](https://www.inkandswitch.com/local-first/) — Ink & Switch
- [CRDTs: The Hard Parts](https://martin.kleppmann.com/2020/07/06/crdt-hard-parts-hydra.html) — Martin Kleppmann
- [PMTiles](https://protomaps.com/docs/pmtiles) — Single-file tile archives
- [Drift](https://drift.simonbinder.eu/) — Reactive persistence library for Flutter (SQLite)
