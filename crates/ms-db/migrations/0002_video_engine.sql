CREATE TABLE IF NOT EXISTS videos (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    title TEXT NOT NULL,
    fps INTEGER NOT NULL DEFAULT 30,
    width INTEGER NOT NULL DEFAULT 1920,
    height INTEGER NOT NULL DEFAULT 1080,
    compact_summary TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS scenes (
    id TEXT PRIMARY KEY NOT NULL,
    video_id TEXT NOT NULL,
    order_index INTEGER NOT NULL DEFAULT 0,
    name TEXT NOT NULL,
    template_id TEXT NOT NULL,
    duration_frames INTEGER NOT NULL DEFAULT 90,
    config_json TEXT NOT NULL DEFAULT '{}',
    content_hash TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (video_id) REFERENCES videos(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS video_versions (
    id TEXT PRIMARY KEY NOT NULL,
    video_id TEXT NOT NULL,
    version_number INTEGER NOT NULL,
    snapshot_json TEXT NOT NULL,
    snapshot_hash TEXT NOT NULL,
    created_by TEXT NOT NULL DEFAULT 'user',
    created_at TEXT NOT NULL,
    FOREIGN KEY (video_id) REFERENCES videos(id) ON DELETE CASCADE,
    UNIQUE(video_id, version_number)
);

CREATE TABLE IF NOT EXISTS jobs (
    id TEXT PRIMARY KEY NOT NULL,
    workspace_id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    video_id TEXT NOT NULL,
    version_id TEXT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'render',
    profile TEXT NOT NULL DEFAULT 'draft',
    status TEXT NOT NULL DEFAULT 'queued',
    progress_pct INTEGER NOT NULL DEFAULT 0,
    error_text TEXT,
    started_at TEXT NOT NULL,
    finished_at TEXT,
    FOREIGN KEY (video_id) REFERENCES videos(id) ON DELETE CASCADE,
    FOREIGN KEY (version_id) REFERENCES video_versions(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS renders (
    id TEXT PRIMARY KEY NOT NULL,
    job_id TEXT NOT NULL UNIQUE,
    version_id TEXT NOT NULL,
    profile TEXT NOT NULL,
    output_path TEXT NOT NULL,
    size_bytes INTEGER NOT NULL DEFAULT 0,
    duration_ms INTEGER NOT NULL DEFAULT 0,
    avg_fps REAL NOT NULL DEFAULT 0,
    peak_ram_mb INTEGER NOT NULL DEFAULT 0,
    sha256 TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (job_id) REFERENCES jobs(id) ON DELETE CASCADE,
    FOREIGN KEY (version_id) REFERENCES video_versions(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_videos_project ON videos(project_id);
CREATE INDEX IF NOT EXISTS idx_scenes_video ON scenes(video_id, order_index ASC);
CREATE INDEX IF NOT EXISTS idx_versions_video ON video_versions(video_id, version_number DESC);
CREATE INDEX IF NOT EXISTS idx_jobs_video ON jobs(video_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_renders_version ON renders(version_id, created_at DESC);
