CREATE TABLE IF NOT EXISTS optimization_recommendations (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    video_id TEXT NOT NULL,
    severity TEXT NOT NULL,
    problem TEXT NOT NULL,
    evidence_json TEXT NOT NULL DEFAULT '{}',
    probable_cause TEXT NOT NULL,
    proposed_solution TEXT NOT NULL,
    estimated_gain TEXT NOT NULL,
    regression_risk TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS agent_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    agent_name TEXT NOT NULL,
    workspace_id TEXT,
    project_id TEXT,
    mcp_calls INTEGER NOT NULL DEFAULT 0,
    bytes_returned INTEGER NOT NULL DEFAULT 0,
    tokens_in INTEGER,
    tokens_out INTEGER,
    started_at TEXT NOT NULL,
    ended_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_recs_project ON optimization_recommendations(project_id, created_at DESC);
