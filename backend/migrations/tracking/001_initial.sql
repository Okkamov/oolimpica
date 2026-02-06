-- Tracking schema: sessions and time-series tracking points (TimescaleDB)
CREATE SCHEMA IF NOT EXISTS tracking;

CREATE TABLE tracking.tracking_sessions (
    id                  UUID PRIMARY KEY,
    activity_instance_id UUID NOT NULL,
    user_id             UUID NOT NULL,
    started_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at        TIMESTAMPTZ,
    point_count         BIGINT NOT NULL DEFAULT 0,
    total_distance_meters DOUBLE PRECISION,
    total_duration_seconds DOUBLE PRECISION,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_tracking_sessions_activity ON tracking.tracking_sessions(activity_instance_id);
CREATE INDEX idx_tracking_sessions_user ON tracking.tracking_sessions(user_id);

CREATE TABLE tracking.tracking_points (
    id          BIGINT GENERATED ALWAYS AS IDENTITY,
    session_id  UUID NOT NULL,
    activity_id UUID NOT NULL,
    user_id     UUID NOT NULL,
    timestamp   TIMESTAMPTZ NOT NULL,
    location    GEOMETRY(PointZ, 4326),
    speed       REAL,
    heading     REAL,
    accuracy    REAL,
    heart_rate  SMALLINT,
    cadence     SMALLINT,
    power       SMALLINT,
    extra       JSONB,
    PRIMARY KEY (timestamp, id)
);

-- Convert to TimescaleDB hypertable with 1-hour chunks
SELECT create_hypertable('tracking.tracking_points', 'timestamp',
    chunk_time_interval => INTERVAL '1 hour',
    if_not_exists => TRUE);

CREATE INDEX idx_tracking_points_session ON tracking.tracking_points(session_id, timestamp DESC);
CREATE INDEX idx_tracking_points_user ON tracking.tracking_points(user_id, timestamp DESC);
