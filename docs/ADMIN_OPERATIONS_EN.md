## Oolimpica – Operations & Reliability Guide (System Administrator, EN)

This document is for **system administrators / SREs** running Oolimpica in staging or production.

It focuses on:

- components and their dependencies,
- common failure modes and symptoms,
- how to investigate and resolve issues,
- operational best practices (backups, monitoring, scaling).

---

### 1. Components and Responsibilities

At a high level the deployed system consists of:

- **Rust monolith** (`ool-monolith`)
  - HTTP API for auth, activities, tracking, scoring, maps, media, social, users.
  - Talks to Postgres, Redis, NATS, MinIO, Meilisearch.

- **Rust gateway** (`ool-gateway`)
  - Optional edge component; may expose WebSocket endpoints and route traffic.

- **Python services** (under `services/*`)
  - Analytics, DSL evaluation, moderation, etc.
  - Communicate with monolith and core databases.

- **Nuxt web frontend**
  - SSR and SPA for the user‑facing web app.
  - Typically runs as a Node.js Nitro server behind a reverse proxy.

- **Flutter mobile app**
  - Deployed to app stores; communicates with the HTTP API over the public internet.

- **Infrastructure dependencies**
  - **PostgreSQL** (with PostGIS + TimescaleDB)
  - **Redis**
  - **NATS**
  - **MinIO** (or another S3‑compatible object store)
  - **Meilisearch**

Most of these are provided in `infra/docker/docker-compose.yml` for local/staging. In production you may replace them with managed services (e.g. RDS, ElastiCache, S3).

---

### 2. Ports and Network Topology (Typical)

Exact ports are environment‑specific, but a common layout is:

- **Monolith API**: `:8080` HTTP
- **Gateway (if used)**: `:8081` HTTP / WebSocket
- **Nuxt web (Nitro)**: `:3000` HTTP
- **Postgres**: `:5432` TCP
- **Redis**: `:6379` TCP
- **NATS**: `:4222` TCP
- **Meilisearch**: `:7700` HTTP
- **MinIO console**: `:9001` HTTP

In Kubernetes, each of these usually has:

- a `Deployment` / `StatefulSet` (Pods),
- a `Service` (ClusterIP),
- optionally an `Ingress` (public routing for web and API).

---

### 3. Health Checks and Basic Diagnostics

#### 3.1. Is the monolith up?

Check:

- Process/container status (systemd, `docker ps`, `kubectl get pods`).
- Logs:
  - systemd: `journalctl -u ool-monolith -f`
  - Docker: `docker logs -f ool-monolith`
  - Kubernetes: `kubectl logs -f deploy/ool-monolith`

Optional HTTP health endpoint (if configured in routes):

- `GET /health` or `GET /metrics` (depends on deployment; you can add a dedicated health route if not present yet).

#### 3.2. Database connectivity

From the monolith Pod or host:

```bash
psql "$DATABASE_URL" -c 'SELECT 1;'
```

Check that:

- connection succeeds;
- latency is reasonable;
- migrations have been applied (tables and schemas exist).

#### 3.3. Redis / NATS / MinIO / Meilisearch

Quick checks:

- Redis:

  ```bash
  redis-cli -u "$REDIS_URL" PING
  ```

- NATS:

  - `nats-server` logs,
  - `nats` CLI if available (`nats server check`).

- MinIO:

  - `mc ls local` (if `mc` is configured),
  - HTTP `GET` on the MinIO console URL.

- Meilisearch:

  ```bash
  curl http://meilisearch:7700/health
  ```

---

### 4. Common Failure Modes and How to Handle Them

#### 4.1. Database down / misconfigured

**Symptoms**

- Monolith logs:
  - connection refused / timeout to Postgres,
  - `sqlx::Error::PoolTimedOut` or similar.
- API requests return `500 Internal Server Error` or `503 Service Unavailable`.

**Actions**

1. Check Postgres Pod/Service or container.
2. Validate `DATABASE_URL` (host, port, user, password, DB name).
3. Ensure migrations have run:

   ```bash
   cd backend
   sqlx migrate info
   ```

4. If the DB was lost or restored from backup:
   - run migrations again,
   - consider reindexing Meilisearch if data changed significantly.

#### 4.2. Redis or NATS issues

**Symptoms**

- Login or refresh token flows become flaky (Redis).
- Realtime tracking, messaging, or scoring events stop flowing (NATS).
- Logs contain connection errors to Redis/NATS.

**Actions**

1. Verify that Redis and NATS are reachable from the monolith:

   ```bash
   redis-cli -u "$REDIS_URL" PING
   # NATS depends on your tooling; check logs and service status.
   ```

2. If pods are crashing, inspect resource limits (CPU/RAM) and disk.
3. Restart Redis/NATS only if necessary; for Redis with data, ensure persistence and backup first.

#### 4.3. MinIO / object storage problems

**Symptoms**

- Media upload endpoints return `500` or `502`.
- Logs mention S3/MinIO errors (failed PUT/GET, signature, permissions).

**Actions**

1. Check MinIO container/pod and credentials:
   - access/secret keys,
   - bucket name.
2. Verify network access from monolith to MinIO endpoint.
3. For production, configure proper IAM/ACLs to avoid accidental data loss.

#### 4.4. Web frontend issues

**Symptoms**

- Web app returns `502/503` from load balancer.
- Browser console shows network errors to `/api` endpoints.

**Actions**

1. Confirm Nuxt server is running (`node .output/server/index.mjs` or equivalent).
2. Check that `NUXT_PUBLIC_API_BASE_URL` is set correctly and reachable from the browser.
3. Verify CORS and any reverse proxy configuration (paths, headers).

#### 4.5. Performance / resource exhaustion

**Symptoms**

- High CPU/RAM on monolith or DB.
- Increased latencies; timeouts.

**Actions**

1. Inspect metrics if available (Prometheus/Grafana).
2. Scale out:
   - increase replicas for monolith/gateway,
   - adjust Postgres resources,
   - add Redis/NATS replicas or vertical scaling.
3. Investigate hotspots:
   - long‑running queries in Postgres,
   - heavy endpoints (tracking, scoring, route comparison).

---

### 5. Backups and Disaster Recovery (DR)

**Postgres**

- Use database‑native backup strategy:
  - logical dumps (`pg_dump`) for small deployments,
  - physical/base backups for larger setups.
- Verify:
  - backups are stored off‑host,
  - periodic restore tests in a separate environment.

**Object storage (MinIO/S3)**

- Configure bucket versioning and lifecycle rules where possible.
- Replicate to another region/bucket if data retention is critical.

**Configs and secrets**

- Store Kubernetes manifests / Helm charts in Git.
- Keep secrets in a dedicated secret manager (Vault/KMS/SOPS).

**DR playbook checklist**

- Can you restore:
  - DB from backup,
  - object storage from replica,
  - configuration from Git?
- Are there documented **RPO/RTO** expectations?

---

### 6. Monitoring and Alerting

Recommended signals:

- **Availability**
  - HTTP 2xx/4xx/5xx ratios on monolith and gateway.
  - Health endpoints `/health` if defined.

- **Performance**
  - Request latencies (p95/p99).
  - DB query timings (slow‑query log).

- **Resource usage**
  - CPU, memory, disk for DB and monolith.
  - Connection pool saturation (DB/Redis).

- **Errors**
  - Application logs with error level.
  - NATS/Redis connection instability.

Use Prometheus + Grafana + Loki/Jaeger as suggested in `docs/ARCHITECTURE.md`. Even if not fully wired yet, plan to:

- expose metrics (Prometheus format) from monolith/gateway,
- centralize logs (Loki/ELK),
- add dashboards for tracking, scoring, and auth flows.

---

### 7. Operational Runbooks (Examples)

**Restart monolith safely (Kubernetes example)**:

```bash
kubectl rollout restart deploy/ool-monolith
kubectl rollout status deploy/ool-monolith
```

**Rolling back to a previous image**:

1. Identify previous image tag (e.g. from Git tag or registry history).
2. Update Deployment image to that tag.
3. Run `kubectl rollout undo` if needed.

**Drain a node for maintenance**:

```bash
kubectl drain <node> --ignore-daemonsets --delete-emptydir-data
```

Then verify that monolith, gateway, and DB pods have rescheduled correctly.

---

### 8. Security Considerations

- Enforce TLS (HTTPS) end‑to‑end.
- Ensure JWT secrets and DB credentials are never committed to Git.
- Limit network access:
  - DB/Redis/NATS should not be directly reachable from the public internet.
  - Only the gateway/web app should be exposed externally.
- Regularly review:
  - dependencies (Rust, Python, npm),
  - Docker base images.

---

This guide should give you enough context to operate Oolimpica safely, understand where failures may occur, and how to respond. As the system evolves, keep this document updated with new runbooks, endpoints, and monitoring conventions.

