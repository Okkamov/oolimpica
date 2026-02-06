-- Support schema: tickets and escalations
CREATE SCHEMA IF NOT EXISTS support;

CREATE TABLE support.tickets (
    id          UUID PRIMARY KEY,
    reporter_id UUID NOT NULL,
    assigned_to UUID,
    subject     TEXT NOT NULL,
    description TEXT NOT NULL,
    priority    TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('low', 'normal', 'high', 'critical')),
    status      TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'in_progress', 'waiting', 'resolved', 'closed')),
    level       INT NOT NULL DEFAULT 1 CHECK (level BETWEEN 1 AND 3),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_tickets_status ON support.tickets(status);

CREATE TABLE support.ticket_messages (
    id          UUID PRIMARY KEY,
    ticket_id   UUID NOT NULL REFERENCES support.tickets(id) ON DELETE CASCADE,
    sender_id   UUID NOT NULL,
    content     TEXT NOT NULL,
    is_internal BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE support.escalations (
    id          UUID PRIMARY KEY,
    ticket_id   UUID NOT NULL REFERENCES support.tickets(id),
    from_level  INT NOT NULL,
    to_level    INT NOT NULL,
    reason      TEXT NOT NULL,
    escalated_by UUID NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
