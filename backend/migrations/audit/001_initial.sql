-- Audit schema: append-only audit event log
CREATE SCHEMA IF NOT EXISTS audit;

CREATE TABLE audit.audit_events (
    id              UUID PRIMARY KEY,
    actor_id        UUID NOT NULL,
    action          TEXT NOT NULL,
    resource_type   TEXT NOT NULL,
    resource_id     TEXT NOT NULL,
    ip_address      TEXT,
    device_id       TEXT,
    details         JSONB,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Append-only: prevent UPDATE and DELETE
CREATE OR REPLACE FUNCTION audit.prevent_modification()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'Audit log entries cannot be modified or deleted';
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_audit_no_update
    BEFORE UPDATE ON audit.audit_events
    FOR EACH ROW EXECUTE FUNCTION audit.prevent_modification();

CREATE TRIGGER trg_audit_no_delete
    BEFORE DELETE ON audit.audit_events
    FOR EACH ROW EXECUTE FUNCTION audit.prevent_modification();

CREATE INDEX idx_audit_actor ON audit.audit_events(actor_id, created_at DESC);
CREATE INDEX idx_audit_action ON audit.audit_events(action, created_at DESC);
CREATE INDEX idx_audit_resource ON audit.audit_events(resource_type, resource_id, created_at DESC);
