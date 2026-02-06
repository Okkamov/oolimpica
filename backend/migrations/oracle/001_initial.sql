-- Oracle schema: registrations and messages
CREATE SCHEMA IF NOT EXISTS oracle;

CREATE TABLE oracle.oracle_registrations (
    id              UUID PRIMARY KEY,
    user_id         UUID NOT NULL,
    activity_id     UUID NOT NULL,
    name            TEXT NOT NULL,
    message_schema  JSONB NOT NULL DEFAULT '{}',
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, activity_id)
);

CREATE TABLE oracle.oracle_messages (
    id              UUID PRIMARY KEY,
    oracle_id       UUID NOT NULL REFERENCES oracle.oracle_registrations(id),
    activity_id     UUID NOT NULL,
    schema_version  TEXT NOT NULL,
    message_type    TEXT NOT NULL,
    timestamp       TIMESTAMPTZ NOT NULL,
    data            JSONB NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_oracle_messages_activity ON oracle.oracle_messages(activity_id, timestamp DESC);
