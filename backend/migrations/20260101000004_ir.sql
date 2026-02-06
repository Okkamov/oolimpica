-- IR schema: Activity IR blobs and versions
CREATE SCHEMA IF NOT EXISTS ir;

CREATE TABLE ir.activity_ir_blobs (
    id              UUID PRIMARY KEY,
    definition_id   UUID NOT NULL,
    schema_version  INT NOT NULL,
    ir_data         JSONB NOT NULL,
    checksum        TEXT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_ir_blobs_definition ON ir.activity_ir_blobs(definition_id);

CREATE TABLE ir.ir_versions (
    id              UUID PRIMARY KEY,
    definition_id   UUID NOT NULL,
    version         INT NOT NULL,
    ir_blob_id      UUID NOT NULL REFERENCES ir.activity_ir_blobs(id),
    published_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(definition_id, version)
);

CREATE TABLE ir.ir_validations (
    id              UUID PRIMARY KEY,
    ir_blob_id      UUID NOT NULL REFERENCES ir.activity_ir_blobs(id),
    is_valid        BOOLEAN NOT NULL,
    errors          JSONB NOT NULL DEFAULT '[]',
    validated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
