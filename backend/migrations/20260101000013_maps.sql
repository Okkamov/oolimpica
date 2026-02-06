-- Maps schema: routes, geofences (PostGIS)
CREATE SCHEMA IF NOT EXISTS maps;

CREATE TABLE maps.routes (
    id              UUID PRIMARY KEY,
    activity_def_id UUID,
    name            TEXT NOT NULL DEFAULT '',
    geometry        GEOMETRY(LineStringZ, 4326) NOT NULL,
    distance_meters DOUBLE PRECISION,
    elevation_gain  DOUBLE PRECISION,
    properties      JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_routes_geometry ON maps.routes USING GIST(geometry);

CREATE TABLE maps.geofences (
    id              UUID PRIMARY KEY,
    activity_def_id UUID,
    name            TEXT NOT NULL DEFAULT '',
    geometry        GEOMETRY(Polygon, 4326) NOT NULL,
    properties      JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_geofences_geometry ON maps.geofences USING GIST(geometry);

CREATE TABLE maps.checkpoints (
    id              UUID PRIMARY KEY,
    route_id        UUID REFERENCES maps.routes(id) ON DELETE CASCADE,
    name            TEXT NOT NULL DEFAULT '',
    location        GEOMETRY(Point, 4326) NOT NULL,
    radius_meters   DOUBLE PRECISION NOT NULL DEFAULT 20.0,
    sequence_order  INT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
