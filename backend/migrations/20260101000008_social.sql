-- Social schema: communities, groups, hierarchy (closure table)
CREATE SCHEMA IF NOT EXISTS social;

CREATE TABLE social.communities (
    id          UUID PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT,
    owner_id    UUID NOT NULL,
    avatar_url  TEXT,
    member_count INT NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE social.community_members (
    community_id UUID NOT NULL REFERENCES social.communities(id) ON DELETE CASCADE,
    user_id      UUID NOT NULL,
    joined_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (community_id, user_id)
);

CREATE TABLE social.groups (
    id          UUID PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT,
    owner_id    UUID NOT NULL,
    avatar_url  TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Direct edges (parent-child relationships)
CREATE TABLE social.group_edges (
    parent_id   UUID NOT NULL REFERENCES social.groups(id) ON DELETE CASCADE,
    child_id    UUID NOT NULL,
    child_type  TEXT NOT NULL CHECK (child_type IN ('individual', 'community', 'group')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (parent_id, child_id)
);

-- Closure table (all ancestor-descendant pairs, including self)
CREATE TABLE social.group_closure (
    ancestor_id   UUID NOT NULL,
    descendant_id UUID NOT NULL,
    depth         SMALLINT NOT NULL CHECK (depth BETWEEN 0 AND 255),
    PRIMARY KEY (ancestor_id, descendant_id)
);

CREATE INDEX idx_group_closure_descendant ON social.group_closure(descendant_id);

-- Cycle detection trigger
CREATE OR REPLACE FUNCTION social.check_no_cycles()
RETURNS TRIGGER AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM social.group_closure
        WHERE ancestor_id = NEW.child_id AND descendant_id = NEW.parent_id
    ) THEN
        RAISE EXCEPTION 'Cycle detected in group hierarchy';
    END IF;
    IF (SELECT COALESCE(MAX(depth), 0) FROM social.group_closure WHERE descendant_id = NEW.parent_id) >= 254 THEN
        RAISE EXCEPTION 'Maximum group nesting depth (255) exceeded';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_check_no_cycles
    BEFORE INSERT ON social.group_edges
    FOR EACH ROW EXECUTE FUNCTION social.check_no_cycles();
