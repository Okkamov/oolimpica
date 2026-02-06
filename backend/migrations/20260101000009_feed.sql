-- Feed schema: publications, feed events, reactions
CREATE SCHEMA IF NOT EXISTS feed;

CREATE TABLE feed.publications (
    id          UUID PRIMARY KEY,
    author_id   UUID NOT NULL,
    content     TEXT NOT NULL DEFAULT '',
    media_ids   UUID[] NOT NULL DEFAULT '{}',
    activity_result_id UUID,
    community_id UUID,
    group_id    UUID,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_publications_author ON feed.publications(author_id, created_at DESC);

CREATE TABLE feed.feed_events (
    id              UUID PRIMARY KEY,
    recipient_id    UUID NOT NULL,
    publication_id  UUID NOT NULL REFERENCES feed.publications(id) ON DELETE CASCADE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_feed_events_recipient ON feed.feed_events(recipient_id, created_at DESC);

CREATE TABLE feed.reactions (
    id              UUID PRIMARY KEY,
    publication_id  UUID NOT NULL REFERENCES feed.publications(id) ON DELETE CASCADE,
    user_id         UUID NOT NULL,
    reaction_type   TEXT NOT NULL DEFAULT 'like',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(publication_id, user_id, reaction_type)
);
