-- Media library assets linked to projects (imported clips, recordings, images, audio).
CREATE TABLE IF NOT EXISTS media_assets (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    filename TEXT NOT NULL,
    rel_path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    size_bytes INTEGER NOT NULL DEFAULT 0,
    duration_sec REAL,
    width INTEGER,
    height INTEGER,
    has_video INTEGER NOT NULL DEFAULT 0,
    has_audio INTEGER NOT NULL DEFAULT 0,
    source_kind TEXT NOT NULL DEFAULT 'import',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_media_assets_project_sha256
    ON media_assets(project_id, sha256);
