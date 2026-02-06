-- Activity schema: definitions, instances, participants
CREATE SCHEMA IF NOT EXISTS activity;

CREATE TABLE activity.sports (
    id          UUID PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    icon_url    TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE activity.activity_definitions (
    id                  UUID PRIMARY KEY,
    version             INT NOT NULL DEFAULT 1,
    author_id           UUID NOT NULL,
    sport_id            UUID NOT NULL REFERENCES activity.sports(id),
    name                TEXT NOT NULL,
    description         TEXT NOT NULL DEFAULT '',
    activity_type       TEXT NOT NULL CHECK (activity_type IN ('individual', 'group')),
    openness            TEXT NOT NULL CHECK (openness IN ('open', 'closed', 'limited')),
    membership_rules    JSONB,
    locality            TEXT NOT NULL CHECK (locality IN ('local', 'global')),
    time_constraint     JSONB NOT NULL,
    roles               JSONB NOT NULL DEFAULT '[]',
    data_sources        JSONB NOT NULL DEFAULT '[]',
    scoring             JSONB NOT NULL,
    additional_settings JSONB NOT NULL DEFAULT '{}',
    state               TEXT NOT NULL DEFAULT 'draft' CHECK (state IN ('draft', 'published', 'deprecated')),
    parent_id           UUID REFERENCES activity.activity_definitions(id),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_activity_defs_author ON activity.activity_definitions(author_id);
CREATE INDEX idx_activity_defs_sport ON activity.activity_definitions(sport_id);
CREATE INDEX idx_activity_defs_state ON activity.activity_definitions(state);

CREATE TABLE activity.activity_instances (
    id              UUID PRIMARY KEY,
    definition_id   UUID NOT NULL REFERENCES activity.activity_definitions(id),
    state           TEXT NOT NULL DEFAULT 'draft' CHECK (state IN ('draft', 'published', 'active', 'paused', 'completed', 'archived', 'cancelled')),
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_activity_instances_def ON activity.activity_instances(definition_id);
CREATE INDEX idx_activity_instances_state ON activity.activity_instances(state);

CREATE TABLE activity.participants (
    id              UUID PRIMARY KEY,
    instance_id     UUID NOT NULL REFERENCES activity.activity_instances(id),
    user_id         UUID NOT NULL,
    role            TEXT NOT NULL DEFAULT 'athlete',
    joined_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    left_at         TIMESTAMPTZ,
    UNIQUE(instance_id, user_id)
);

CREATE TABLE activity.activity_results (
    id              UUID PRIMARY KEY,
    instance_id     UUID NOT NULL UNIQUE REFERENCES activity.activity_instances(id),
    rankings        JSONB NOT NULL DEFAULT '[]',
    finalized_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
