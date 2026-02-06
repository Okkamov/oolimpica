# ADR-003: WebSocket + NATS for Real-Time Communication

**Status:** Proposed  
**Date:** 2026-02-06  
**Deciders:** Architecture Team  

## Context

Oolimpica requires real-time communication for several features:

1. **Live Tracking** — sub-second position updates from participants to spectators (p95 < 1s)
2. **In-Activity Messaging** — team chat, athlete-coach communication during activities
3. **Social Notifications** — feed updates, message notifications, activity invitations
4. **Real-time Scoring** — leaderboard updates during competitions

The system must support **1 million concurrent connections** on a startup budget. This means:
- Efficient per-connection memory usage
- Horizontal scaling of connection handlers
- Fast message routing (topic-based pub/sub)
- Graceful handling of disconnections and reconnections

## Decision

We will use a **two-layer real-time architecture**:

### Layer 1: Client ↔ Gateway (WebSocket)

- **Protocol:** WebSocket over TLS (wss://)
- **Implementation:** Rust with `tokio-tungstenite` in the API Gateway (`ool-gateway`)
- **Scaling:** Each gateway instance handles ~50,000 concurrent connections
- **Load balancing:** L4 load balancer with sticky sessions (IP hash or connection ID cookie)

### Layer 2: Gateway ↔ Services (NATS)

- **Protocol:** NATS protocol (lightweight, text-based)
- **Implementation:** NATS server cluster (3–5 nodes)
- **Patterns:**
  - **Pub/Sub** — for real-time fan-out (tracking updates, score changes)
  - **Request/Reply** — for synchronous service calls
  - **JetStream** — for durable event streaming (activity events, audit log)

### Architecture

```
Clients (1M)
    │
    │ WebSocket (wss://)
    ▼
┌────────────────────────────┐
│   L4 Load Balancer          │
│   (sticky sessions)         │
└──────────┬─────────────────┘
           │
    ┌──────┴──────┬──────────────┐
    ▼             ▼              ▼
┌────────┐  ┌────────┐   ┌────────┐
│Gateway │  │Gateway │   │Gateway │    ... ×20
│  #1    │  │  #2    │   │  #3    │
│ 50K WS │  │ 50K WS │   │ 50K WS │
└───┬────┘  └───┬────┘   └───┬────┘
    │           │             │
    └───────────┼─────────────┘
                │
         ┌──────▼──────┐
         │ NATS Cluster │
         │  (3-5 nodes) │
         └──────┬───────┘
                │
    ┌───────────┼──────────────┐
    ▼           ▼              ▼
┌────────┐ ┌─────────┐  ┌──────────┐
│Tracking│ │ Scoring │  │  Social  │
│Service │ │ Service │  │ Service  │
└────────┘ └─────────┘  └──────────┘
```

### Topic Structure

```
ool.tracking.{activity_id}          # GPS/sensor updates for an activity
ool.scoring.{activity_id}           # Score/leaderboard updates
ool.chat.{conversation_id}          # Chat messages
ool.activity.{activity_id}.events   # Activity state changes
ool.user.{user_id}.notifications    # Personal notifications
ool.community.{community_id}.feed   # Community feed events
```

### Client Subscription Management

Each WebSocket connection maintains a set of **subscriptions**:
- When a client opens the tracking view for activity X, gateway subscribes to `ool.tracking.X` on NATS
- Gateway aggregates subscriptions: if 1000 clients watch the same activity, only 1 NATS subscription exists per gateway instance
- Gateway fans out NATS messages to all subscribed WebSocket connections locally

### Message Format (Client Protocol)

```json
// Client → Server (subscribe)
{"type": "subscribe", "topic": "tracking:abc-123", "id": "sub-1"}

// Server → Client (message)
{"type": "message", "topic": "tracking:abc-123", "data": {...}, "ts": 1738857600}

// Client → Server (publish — e.g., tracking data)
{"type": "publish", "topic": "tracking:abc-123", "data": {"lat": 40.7, "lon": -74.0, "speed": 5.2}}

// Server → Client (ack)
{"type": "ack", "id": "msg-456"}
```

### Reconnection Protocol

1. Client maintains a `last_received_seq` per topic
2. On reconnect, client sends `{"type": "resume", "subscriptions": [{"topic": "...", "last_seq": 42}]}`
3. Gateway replays missed messages from NATS JetStream (if within retention window)
4. If gap is too large, server sends `{"type": "reset", "topic": "..."}` and client fetches full state via HTTP

## Consequences

### Positive

- **Low latency** — NATS adds < 5ms; total p95 well under 1s target
- **Horizontal scaling** — add gateway instances for more connections
- **Efficient fan-out** — NATS handles topic-based routing natively
- **Lightweight** — NATS has minimal resource overhead (~50MB RAM for a node)
- **Durable when needed** — JetStream provides persistence for critical events
- **Simple operations** — NATS cluster is self-healing with built-in clustering

### Negative

- **Two-hop latency** — client → gateway → NATS → service (vs. direct client → service)
- **State management** — gateway must track per-connection subscriptions
- **Message ordering** — NATS guarantees ordering per subject; cross-subject ordering requires application logic
- **JetStream complexity** — durable streaming adds operational overhead vs. pure pub/sub

### Latency Budget Breakdown

| Hop | p50 | p95 | p99 |
|-----|-----|-----|-----|
| Client → Gateway (WS) | 20ms | 50ms | 100ms |
| Gateway → NATS | 1ms | 3ms | 5ms |
| NATS → Service | 1ms | 3ms | 5ms |
| Service processing | 10ms | 50ms | 100ms |
| Service → NATS (response) | 1ms | 3ms | 5ms |
| NATS → Gateway | 1ms | 3ms | 5ms |
| Gateway → Client (WS) | 20ms | 50ms | 100ms |
| **Total** | **54ms** | **162ms** | **320ms** |

All well within the 1-second p95 target.

## Alternatives Considered

### 1. Redis Pub/Sub
- **Pros:** Already in stack for caching
- **Rejected because:** No persistence, no replay on reconnect, limited topic routing, higher memory per connection

### 2. Kafka / Redpanda
- **Pros:** Strong durability, high throughput
- **Rejected because:** High latency (batching), heavy resource requirements, operational complexity for a startup, designed for log processing not real-time messaging

### 3. Server-Sent Events (SSE) instead of WebSocket
- **Pros:** Simpler protocol, HTTP/2 compatible
- **Rejected because:** Unidirectional (server → client only); would require separate POST endpoints for client → server messages; no native binary frame support

### 4. gRPC Streaming
- **Pros:** Strong typing, bidirectional
- **Rejected because:** Poor browser support (requires grpc-web proxy), higher per-connection overhead

### 5. Custom TCP Protocol
- **Pros:** Maximum efficiency
- **Rejected because:** Development and maintenance cost, no ecosystem tooling, client library development for every platform

## References

- [NATS Documentation](https://docs.nats.io/)
- [NATS JetStream](https://docs.nats.io/nats-concepts/jetstream) — Persistent streaming
- [tokio-tungstenite](https://github.com/snapview/tokio-tungstenite) — Rust WebSocket library
- [Discord Engineering: How Discord Stores Trillions of Messages](https://discord.com/blog/how-discord-stores-trillions-of-messages) — Reference architecture for high-connection-count messaging
