-- Moderation schema: policies, reports, actions
CREATE SCHEMA IF NOT EXISTS moderation;

CREATE TABLE moderation.moderation_policies (
    id          UUID PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT,
    entity_type TEXT CHECK (entity_type IN ('global', 'community', 'group')),
    entity_id   UUID,
    rules       JSONB NOT NULL DEFAULT '[]',
    enabled     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE moderation.content_reports (
    id          UUID PRIMARY KEY,
    reporter_id UUID NOT NULL,
    target_type TEXT NOT NULL,
    target_id   UUID NOT NULL,
    reason      TEXT NOT NULL,
    description TEXT,
    tier        TEXT NOT NULL CHECK (tier IN ('community', 'platform', 'tech_support')),
    status      TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'under_review', 'resolved', 'escalated', 'dismissed')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    resolved_at TIMESTAMPTZ
);

CREATE INDEX idx_content_reports_status ON moderation.content_reports(status);

CREATE TABLE moderation.moderation_actions (
    id          UUID PRIMARY KEY,
    report_id   UUID REFERENCES moderation.content_reports(id),
    moderator_id UUID NOT NULL,
    action      TEXT NOT NULL,
    reason      TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
