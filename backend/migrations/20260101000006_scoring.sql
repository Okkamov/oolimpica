-- Scoring schema: scores and leaderboards
CREATE SCHEMA IF NOT EXISTS scoring;

CREATE TABLE scoring.scores (
    id                  UUID PRIMARY KEY,
    activity_instance_id UUID NOT NULL,
    user_id             UUID NOT NULL,
    value               DOUBLE PRECISION NOT NULL DEFAULT 0,
    breakdown           JSONB,
    computed_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(activity_instance_id, user_id)
);

CREATE INDEX idx_scores_instance ON scoring.scores(activity_instance_id);

CREATE TABLE scoring.leaderboards (
    id                  UUID PRIMARY KEY,
    activity_instance_id UUID NOT NULL,
    user_id             UUID NOT NULL,
    display_name        TEXT NOT NULL DEFAULT '',
    rank                INT NOT NULL,
    score               DOUBLE PRECISION NOT NULL,
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(activity_instance_id, user_id)
);

CREATE INDEX idx_leaderboards_instance_rank ON scoring.leaderboards(activity_instance_id, rank);
