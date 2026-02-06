-- IAM schema: ABAC policies, role assignments
CREATE SCHEMA IF NOT EXISTS iam;

CREATE TABLE iam.roles (
    id          UUID PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed system roles
INSERT INTO iam.roles (id, name, description) VALUES
    ('00000000-0000-0000-0000-000000000001', 'individual', 'Regular user'),
    ('00000000-0000-0000-0000-000000000002', 'owner', 'Community/group owner'),
    ('00000000-0000-0000-0000-000000000003', 'moderator', 'Community/group moderator'),
    ('00000000-0000-0000-0000-000000000004', 'oracle', 'Oracle data provider'),
    ('00000000-0000-0000-0000-000000000005', 'tech_support', 'Technical support');

CREATE TABLE iam.role_assignments (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL,
    role_id     UUID NOT NULL REFERENCES iam.roles(id),
    scope_type  TEXT, -- 'global', 'community', 'group', 'activity'
    scope_id    UUID, -- NULL for global scope
    granted_by  UUID,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, role_id, scope_type, scope_id)
);

CREATE INDEX idx_role_assignments_user ON iam.role_assignments(user_id);

CREATE TABLE iam.policies (
    id            UUID PRIMARY KEY,
    name          TEXT NOT NULL,
    description   TEXT,
    subject_attrs JSONB NOT NULL DEFAULT '{}',
    action        TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    resource_attrs JSONB NOT NULL DEFAULT '{}',
    context_attrs JSONB NOT NULL DEFAULT '{}',
    effect        TEXT NOT NULL CHECK (effect IN ('allow', 'deny')),
    priority      INT NOT NULL DEFAULT 0,
    enabled       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
