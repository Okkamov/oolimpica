-- Notification schema: queue, preferences, push tokens
CREATE SCHEMA IF NOT EXISTS notification;

CREATE TABLE notification.notification_queue (
    id              UUID PRIMARY KEY,
    recipient_id    UUID NOT NULL,
    notification_type TEXT NOT NULL,
    title           TEXT NOT NULL,
    body            TEXT NOT NULL,
    data            JSONB NOT NULL DEFAULT '{}',
    read            BOOLEAN NOT NULL DEFAULT FALSE,
    sent_at         TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_notifications_recipient ON notification.notification_queue(recipient_id, created_at DESC);

CREATE TABLE notification.notification_preferences (
    user_id         UUID PRIMARY KEY,
    email_enabled   BOOLEAN NOT NULL DEFAULT TRUE,
    push_enabled    BOOLEAN NOT NULL DEFAULT TRUE,
    digest_interval TEXT NOT NULL DEFAULT 'daily' CHECK (digest_interval IN ('realtime', 'hourly', 'daily', 'weekly', 'off')),
    muted_types     TEXT[] NOT NULL DEFAULT '{}',
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE notification.push_tokens (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL,
    token       TEXT NOT NULL UNIQUE,
    platform    TEXT NOT NULL CHECK (platform IN ('web', 'android', 'ios')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_push_tokens_user ON notification.push_tokens(user_id);
