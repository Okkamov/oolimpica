# C4 Architecture Diagrams — Oolimpica

## Level 1: System Context Diagram

```mermaid
C4Context
    title System Context Diagram — Oolimpica

    Person(athlete, "Athlete / Amateur", "Creates activities, tracks workouts, participates in competitions")
    Person(coach, "Coach / Expert", "Provides coaching, analyzes performance")
    Person(moderator, "Community Moderator", "Manages community content")
    Person(techsupport, "Tech Support", "Resolves technical issues, manages platform")

    System(oolimpica, "Oolimpica Platform", "Automates amateur sports competitions with Activity Designer, Live Tracking, Social Network, and Analytics")

    System_Ext(strava, "Strava", "Activity import (GPX, FIT)")
    System_Ext(osm, "OpenStreetMap", "Map tiles and geodata")
    System_Ext(weather, "Weather APIs", "Environmental data oracle")
    System_Ext(mcp_ai, "MCP AI Services", "AI coaching and moderation")
    System_Ext(email, "Email Service", "Transactional emails, MFA codes")
    System_Ext(push, "Push Notification Service", "FCM / APNs")

    Rel(athlete, oolimpica, "Uses", "HTTPS, WSS")
    Rel(coach, oolimpica, "Uses", "HTTPS, WSS")
    Rel(moderator, oolimpica, "Manages", "HTTPS")
    Rel(techsupport, oolimpica, "Administers", "HTTPS")

    Rel(oolimpica, strava, "Imports activities", "REST API")
    Rel(oolimpica, osm, "Fetches map tiles", "HTTPS")
    Rel(oolimpica, weather, "Fetches weather data", "REST API")
    Rel(oolimpica, mcp_ai, "AI queries", "MCP Protocol")
    Rel(oolimpica, email, "Sends emails", "SMTP / API")
    Rel(oolimpica, push, "Sends notifications", "FCM / APNs API")
```

## Level 2: Container Diagram

```mermaid
C4Container
    title Container Diagram — Oolimpica Platform

    Person(user, "User", "Athlete, Coach, Moderator, or Tech Support")

    Container_Boundary(clients, "Client Applications") {
        Container(web, "Web Application", "SvelteKit PWA", "Main user interface with offline support")
        Container(mobile, "Mobile App", "Flutter", "Native mobile experience with offline tracking")
        Container(support_ui, "Support Dashboard", "SvelteKit", "Technical support and moderation interface")
    }

    Container_Boundary(edge, "Edge Layer") {
        Container(cdn, "CDN", "Cloudflare / Bunny.net", "Static assets, media delivery, DDoS protection")
        Container(gateway, "API Gateway", "Rust (axum + tokio)", "HTTP/WS routing, auth verification, rate limiting. Scales to 20 instances for 1M connections")
    }

    Container_Boundary(app, "Application Layer") {
        Container(monolith, "Core Services", "Rust Modular Monolith", "Activity, Designer, Tracking, Scoring, Social, Feed, Forum, Messaging, Auth, Media, Maps, Oracle, Notification, Support")
        Container(analytics, "Analytics Service", "Python (FastAPI)", "Post-activity analysis, comparison, visualization")
        Container(dsl_runtime, "DSL Runtime", "Python + starlark-rust", "Starlark activity DSL execution and validation")
        Container(moderation, "Moderation Service", "Python (FastAPI)", "Content moderation, MCP integration, compliance")
        Container(coach, "Coach Service", "Python (FastAPI)", "AI coaching, plugin management, MCP gateway")
        Container(integration, "Integration Service", "Python (FastAPI)", "Strava import, external API connectors")
    }

    Container_Boundary(data, "Data Layer") {
        ContainerDb(postgres, "PostgreSQL", "PostgreSQL 16 + PostGIS + TimescaleDB", "Primary data store. Activity definitions, user data, social graph, time-series tracking")
        ContainerDb(redis, "Redis Cluster", "Redis 7", "Sessions, cache, rate limits, real-time presence, feed materialization")
        ContainerDb(nats, "NATS Cluster", "NATS + JetStream", "Real-time pub/sub messaging, durable event streams, inter-service communication")
        ContainerDb(s3, "Object Storage", "MinIO (S3-compatible)", "Media files, GPX/FIT uploads, offline map tiles, DSL artifacts")
        ContainerDb(search, "Search Engine", "Meilisearch", "Full-text search for users, activities, communities, forum posts")
    }

    Rel(user, web, "Uses", "HTTPS")
    Rel(user, mobile, "Uses", "HTTPS, WSS")
    Rel(user, support_ui, "Administers", "HTTPS")

    Rel(web, cdn, "Static assets", "HTTPS")
    Rel(web, gateway, "API calls + WebSocket", "HTTPS, WSS")
    Rel(mobile, cdn, "Media", "HTTPS")
    Rel(mobile, gateway, "API calls + WebSocket", "HTTPS, WSS")
    Rel(support_ui, gateway, "API calls", "HTTPS")

    Rel(gateway, monolith, "Routes requests", "In-process / gRPC")
    Rel(gateway, nats, "Pub/Sub bridge", "NATS protocol")

    Rel(monolith, postgres, "Reads/Writes", "SQL (deadpool-postgres)")
    Rel(monolith, redis, "Cache/Sessions", "Redis protocol")
    Rel(monolith, nats, "Events", "NATS protocol")
    Rel(monolith, s3, "Media/Files", "S3 API")
    Rel(monolith, search, "Indexing/Search", "HTTP API")

    Rel(monolith, analytics, "Analytics queries", "gRPC")
    Rel(monolith, dsl_runtime, "DSL execution", "gRPC")
    Rel(monolith, moderation, "Content check", "gRPC")
    Rel(monolith, coach, "Coaching requests", "gRPC")
    Rel(monolith, integration, "Import triggers", "gRPC")

    Rel(analytics, postgres, "Reads", "SQL (read replica)")
    Rel(moderation, nats, "Events", "NATS protocol")
    Rel(integration, s3, "File storage", "S3 API")
```

## Level 3: Component Diagram — Rust Modular Monolith

```mermaid
C4Component
    title Component Diagram — Rust Modular Monolith (Core Services)

    Container_Boundary(monolith, "Core Services (Rust Modular Monolith)") {

        Component(activity, "ool-activity", "Rust crate", "Activity Definition CRUD, lifecycle state machine, versioning")
        Component(designer, "ool-designer", "Rust crate", "Visual editor backend, wizard logic, preset management")
        Component(tracking, "ool-tracking", "Rust crate", "GPS/sensor data ingestion, normalization, buffering, stream processing")
        Component(scoring, "ool-scoring", "Rust crate", "Rule evaluation, real-time scoring, leaderboard computation")
        Component(social, "ool-social", "Rust crate", "Community/group management, hierarchy enforcement (≤16 depth), membership")
        Component(feed, "ool-feed", "Rust crate", "Activity feed generation, fan-out-on-write/read, aggregation")
        Component(forum, "ool-forum", "Rust crate", "Threaded discussions, per-community forums")
        Component(messaging, "ool-messaging", "Rust crate", "1:1 and group messaging, in-activity chat")
        Component(auth, "ool-auth", "Rust crate", "Registration, login, MFA (TOTP), JWT, RBAC, session management")
        Component(media, "ool-media", "Rust crate", "Upload handling, image/video processing pipeline, CDN integration")
        Component(maps, "ool-maps", "Rust crate", "OSM tile serving, route definition, geofencing, route accuracy evaluation")
        Component(oracle, "ool-oracle", "Rust crate", "Oracle registration, message ingestion, schema validation, event routing")
        Component(notification, "ool-notification", "Rust crate", "Push notifications, email, in-app alerts, digest generation")
        Component(support, "ool-support", "Rust crate", "Ticket management, escalation, agent assignment")

        Component(domain, "ool-domain", "Rust crate (shared)", "Core domain types: User, Activity, Community, Group, Oracle, etc.")
        Component(events, "ool-events", "Rust crate (shared)", "Domain event definitions and event bus abstraction")
        Component(db, "ool-db", "Rust crate (shared)", "Database abstractions, repository traits, connection pooling")

        Rel(activity, domain, "Uses types")
        Rel(activity, events, "Emits events")
        Rel(activity, db, "Persists via")

        Rel(designer, activity, "Creates/modifies activities")
        Rel(tracking, scoring, "Feeds data to")
        Rel(tracking, maps, "Route accuracy check")
        Rel(scoring, activity, "Updates activity state")
        Rel(oracle, scoring, "Provides data to")

        Rel(social, feed, "Triggers feed updates")
        Rel(feed, notification, "Triggers notifications")
        Rel(messaging, notification, "Triggers notifications")

        Rel(auth, domain, "User management")
    }
```

## Level 3: Component Diagram — Activity Designer

```mermaid
C4Component
    title Component Diagram — Activity Designer

    Container_Boundary(designer_sys, "Activity Designer System") {

        Component(visual_api, "Visual Editor API", "Rust (axum handlers)", "REST endpoints for visual Activity editor. Serves form schemas, validates partial updates")
        Component(wizard_api, "Wizard API", "Rust (axum handlers)", "Step-by-step wizard endpoints. Manages wizard state, validates each step, suggests defaults")
        Component(dsl_api, "DSL API", "Rust (axum handlers)", "DSL code submission, validation, execution results. Syntax highlighting support")
        Component(preset_mgr, "Preset Manager", "Rust", "CRUD for built-in and user presets. Fork-from-preset logic. Preset catalog")
        Component(template_engine, "Template Engine", "Rust", "Generates ActivityDefinition from wizard answers or visual editor state")
        Component(validator, "Validator", "Rust", "Validates ActivityDefinition against business rules, completeness checks")
        Component(dsl_sandbox, "DSL Sandbox", "Rust (starlark-rust) + Python fallback", "Sandboxed Starlark execution. CPU/memory limited. Produces validated ActivityDefinition")
        Component(map_editor, "Map Editor Backend", "Rust", "Route creation, checkpoint definition, geofence validation using PostGIS")
        Component(version_mgr, "Version Manager", "Rust", "Copy-on-write versioning. Diff computation. Activity history")

        Rel(visual_api, template_engine, "Converts form data")
        Rel(wizard_api, template_engine, "Converts wizard answers")
        Rel(dsl_api, dsl_sandbox, "Executes DSL code")
        Rel(template_engine, validator, "Validates output")
        Rel(dsl_sandbox, validator, "Validates output")
        Rel(visual_api, preset_mgr, "Loads presets")
        Rel(wizard_api, preset_mgr, "Suggests presets")
        Rel(visual_api, map_editor, "Route editing")
        Rel(validator, version_mgr, "Stores validated version")
    }
```

## Level 3: Component Diagram — Live Tracking

```mermaid
C4Component
    title Component Diagram — Live Tracking Pipeline

    Container_Boundary(tracking_sys, "Live Tracking System") {

        Component(ws_handler, "WebSocket Handler", "Rust (tokio-tungstenite)", "Accepts tracking data via WebSocket. Per-connection actor model. Backpressure control")
        Component(http_handler, "HTTP Upload Handler", "Rust (axum)", "Accepts GPX/FIT file uploads. Parses and converts to tracking points")
        Component(normalizer, "Data Normalizer", "Rust", "Converts various input formats to unified TrackingPoint. Unit conversion, coordinate validation")
        Component(deduplicator, "Deduplicator", "Rust", "Idempotent processing. Detects duplicate points by (session_id, timestamp, client_id)")
        Component(validator, "Geo Validator", "Rust", "Validates GPS coordinates. Detects impossible speeds. Checks geofence boundaries")
        Component(route_checker, "Route Accuracy Checker", "Rust", "Compares live track against defined route. Fréchet distance. Checkpoint detection")
        Component(event_router, "Event Router", "Rust + NATS", "Routes validated tracking data to scoring engine and real-time fanout")
        Component(ts_writer, "Time-Series Writer", "Rust", "Batch inserts to TimescaleDB. COPY protocol for throughput. 1-hour chunk partitioning")
        Component(fanout, "Real-Time Fanout", "Rust + NATS", "Publishes position updates to NATS topics. Gateway instances deliver to subscribed clients")
        Component(offline_sync, "Offline Sync Handler", "Rust", "Processes batched offline data. Applies deduplication. Retroactive scoring")

        Rel(ws_handler, normalizer, "Raw data")
        Rel(http_handler, normalizer, "Parsed file data")
        Rel(normalizer, deduplicator, "Normalized points")
        Rel(deduplicator, validator, "Unique points")
        Rel(validator, route_checker, "Valid points")
        Rel(validator, event_router, "Valid points")
        Rel(route_checker, event_router, "Route status")
        Rel(event_router, ts_writer, "Persist")
        Rel(event_router, fanout, "Broadcast")
        Rel(offline_sync, normalizer, "Batched data")
    }
```

## Deployment Diagram

```mermaid
C4Deployment
    title Deployment Diagram — Oolimpica (Phase 1)

    Deployment_Node(cloud, "Cloud Provider (Hetzner / OVH)") {

        Deployment_Node(k8s, "Kubernetes Cluster (k3s)") {

            Deployment_Node(edge_ns, "Namespace: edge") {
                Container(lb, "Ingress / L4 LB", "nginx-ingress", "TLS termination, L4 sticky sessions for WebSocket")
                Container(gw1, "Gateway ×3", "Rust container", "50K WS connections each. HTTP routing + WS management")
            }

            Deployment_Node(app_ns, "Namespace: app") {
                Container(mono1, "Monolith ×3-5", "Rust container", "All core modules. HPA based on CPU + connection count")
                Container(py_analytics, "Analytics ×1-3", "Python container", "FastAPI. gRPC to monolith")
                Container(py_dsl, "DSL Runtime ×1-3", "Python container", "Starlark execution. gRPC to monolith")
                Container(py_mod, "Moderation ×1-3", "Python container", "Content moderation. MCP integration")
            }

            Deployment_Node(data_ns, "Namespace: data") {
                ContainerDb(pg_primary, "PostgreSQL Primary", "PostgreSQL 16", "4 vCPU, 16GB RAM, 500GB SSD. PostGIS + TimescaleDB")
                ContainerDb(pg_replica, "PostgreSQL Replica", "PostgreSQL 16", "Read queries from analytics + feed")
                ContainerDb(redis_cl, "Redis ×3", "Redis 7 Cluster", "Sessions, cache, presence, rate limits")
                ContainerDb(nats_cl, "NATS ×3", "NATS + JetStream", "Real-time messaging, event streaming")
                ContainerDb(meili, "Meilisearch ×1", "Meilisearch", "Full-text search index")
                ContainerDb(minio, "MinIO ×1", "MinIO", "S3-compatible object storage. 2TB HDD")
            }

            Deployment_Node(obs_ns, "Namespace: observability") {
                Container(prom, "Prometheus", "Metrics collection")
                Container(grafana, "Grafana", "Dashboards")
                Container(loki, "Loki", "Log aggregation")
                Container(jaeger, "Jaeger", "Distributed tracing")
            }
        }
    }

    Deployment_Node(cdn_node, "CDN (Cloudflare)") {
        Container(cdn_edge, "CDN Edge", "Static assets + media delivery + DDoS protection")
    }
```

## Data Flow Diagram — Live Tracking Session

```mermaid
sequenceDiagram
    participant M as Mobile App
    participant GW as API Gateway
    participant TK as Tracking Module
    participant SC as Scoring Module
    participant NT as NATS
    participant TS as TimescaleDB
    participant SP as Spectator (Web)

    M->>GW: Connect WebSocket (auth token)
    GW->>GW: Validate JWT, establish connection
    GW->>NT: Subscribe to ool.tracking.{activity_id}

    loop Every 1 second
        M->>GW: WS: {lat, lon, speed, hr, ts}
        GW->>TK: Forward tracking point
        TK->>TK: Normalize, validate, dedup
        TK->>TS: Batch insert (COPY)
        TK->>NT: Publish to ool.tracking.{activity_id}
        NT->>SC: Deliver to Scoring subscriber
        SC->>SC: Evaluate scoring rules
        SC->>NT: Publish to ool.scoring.{activity_id}
    end

    SP->>GW: Connect WebSocket, subscribe to activity
    GW->>NT: Subscribe to ool.tracking.{activity_id} + ool.scoring.{activity_id}

    loop Real-time updates
        NT->>GW: Tracking + Scoring updates
        GW->>SP: WS: {positions, scores, leaderboard}
    end

    Note over M,GW: If offline: data saved to SQLite,<br/>synced when reconnected
```

## Data Flow Diagram — Activity Designer (Wizard → Publish)

```mermaid
sequenceDiagram
    participant U as User (Web/Mobile)
    participant DS as Designer Module
    participant DL as DSL Sandbox
    participant MP as Map Module
    participant AC as Activity Module
    participant DB as PostgreSQL

    U->>DS: Start Wizard (POST /api/v1/designer/wizard/start)
    DS->>DB: Load presets catalog
    DS->>U: Step 1: Sport selection (with suggestions)

    U->>DS: Select sport: "Cross-Country Down Pillow Kicking"
    DS->>U: Step 2: Basic info

    U->>DS: Name: "Alabama Championships 2026"
    DS->>U: Step 3: Type & Structure

    loop Steps 3-9
        U->>DS: Provide step answers
        DS->>DS: Validate step, compute next step
        DS->>U: Next step with smart defaults
    end

    U->>DS: Step 5: Define route on map
    DS->>MP: Create route geometry
    MP->>MP: Validate route, compute checkpoints
    MP->>DS: Route + checkpoints

    opt User writes custom scoring DSL
        U->>DS: Submit Starlark code
        DS->>DL: Execute in sandbox (5s timeout, 64MB limit)
        DL->>DL: Parse, validate, dry-run
        DL->>DS: Validated scoring function
    end

    U->>DS: Finish Wizard → Review
    DS->>DS: Build complete ActivityDefinition
    DS->>AC: Create Activity (Draft)
    AC->>DB: Insert activity_definitions (version 1)
    AC->>U: Activity created (Draft)

    U->>AC: Publish Activity
    AC->>AC: State: Draft → Published
    AC->>DB: Update state
    AC->>U: Activity published, accepting participants
```
