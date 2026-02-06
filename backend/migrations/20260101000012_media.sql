-- Media schema: uploaded files and variants
CREATE SCHEMA IF NOT EXISTS media;

CREATE TABLE media.media_objects (
    id              UUID PRIMARY KEY,
    uploader_id     UUID NOT NULL,
    filename        TEXT NOT NULL,
    content_type    TEXT NOT NULL,
    size_bytes      BIGINT NOT NULL,
    storage_key     TEXT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE media.media_variants (
    id              UUID PRIMARY KEY,
    media_id        UUID NOT NULL REFERENCES media.media_objects(id) ON DELETE CASCADE,
    variant_type    TEXT NOT NULL,
    storage_key     TEXT NOT NULL,
    width           INT,
    height          INT,
    size_bytes      BIGINT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_media_variants_media ON media.media_variants(media_id);
