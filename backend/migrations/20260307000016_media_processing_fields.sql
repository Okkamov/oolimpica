ALTER TABLE media.media_objects
ADD COLUMN cdn_url TEXT,
ADD COLUMN processing_status TEXT NOT NULL DEFAULT 'pending',
ADD COLUMN updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
