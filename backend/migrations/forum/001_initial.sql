-- Forum schema: threads and posts
CREATE SCHEMA IF NOT EXISTS forum;

CREATE TABLE forum.forum_configs (
    id              UUID PRIMARY KEY,
    entity_type     TEXT NOT NULL CHECK (entity_type IN ('community', 'group')),
    entity_id       UUID NOT NULL,
    enabled         BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(entity_type, entity_id)
);

CREATE TABLE forum.threads (
    id              UUID PRIMARY KEY,
    forum_config_id UUID NOT NULL REFERENCES forum.forum_configs(id) ON DELETE CASCADE,
    author_id       UUID NOT NULL,
    title           TEXT NOT NULL,
    pinned          BOOLEAN NOT NULL DEFAULT FALSE,
    locked          BOOLEAN NOT NULL DEFAULT FALSE,
    post_count      INT NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_threads_forum ON forum.threads(forum_config_id, created_at DESC);

CREATE TABLE forum.posts (
    id          UUID PRIMARY KEY,
    thread_id   UUID NOT NULL REFERENCES forum.threads(id) ON DELETE CASCADE,
    author_id   UUID NOT NULL,
    content     TEXT NOT NULL,
    parent_id   UUID REFERENCES forum.posts(id),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_posts_thread ON forum.posts(thread_id, created_at ASC);
