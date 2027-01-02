CREATE TABLE IF NOT EXISTS workspaces (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    root_path TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY NOT NULL,
    workspace_id TEXT NOT NULL,
    name TEXT NOT NULL,
    slug TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    compact_summary TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (workspace_id) REFERENCES workspaces(id) ON DELETE CASCADE,
    UNIQUE(workspace_id, slug)
);

CREATE TABLE IF NOT EXISTS brand_kits (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL UNIQUE,
    colors_json TEXT NOT NULL DEFAULT '{}',
    typography_json TEXT NOT NULL DEFAULT '{}',
    radii_json TEXT NOT NULL DEFAULT '{}',
    motion_rules_json TEXT NOT NULL DEFAULT '{}',
    updated_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS external_project_connections (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    local_path TEXT NOT NULL,
    framework TEXT NOT NULL DEFAULT 'unknown',
    last_scan_at TEXT,
    tree_fingerprint TEXT,
    permissions_json TEXT NOT NULL DEFAULT '{"read":true,"write":false}',
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS assets (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT,
    scope TEXT NOT NULL DEFAULT 'project',
    kind TEXT NOT NULL,
    path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    size_bytes INTEGER NOT NULL DEFAULT 0,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS project_history (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    action TEXT NOT NULL,
    diff_json TEXT NOT NULL DEFAULT '{}',
    actor TEXT NOT NULL DEFAULT 'user',
    created_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS metric_samples (
    id TEXT PRIMARY KEY NOT NULL,
    ts TEXT NOT NULL,
    scope TEXT NOT NULL,
    workspace_id TEXT,
    project_id TEXT,
    job_id TEXT,
    cpu_pct REAL NOT NULL DEFAULT 0,
    ram_mb INTEGER NOT NULL DEFAULT 0,
    gpu_pct REAL,
    vram_mb INTEGER,
    disk_io_kb INTEGER NOT NULL DEFAULT 0,
    net_io_kb INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_projects_workspace ON projects(workspace_id);
CREATE INDEX IF NOT EXISTS idx_history_project ON project_history(project_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_metrics_ts ON metric_samples(ts DESC);
