-- One queue for every render of a film, asked by the portal or by an AI.
CREATE TABLE IF NOT EXISTS film_renders (
    id TEXT PRIMARY KEY NOT NULL,
    film_id TEXT NOT NULL,
    film_title TEXT NOT NULL,
    profile TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'queued',
    priority INTEGER NOT NULL DEFAULT 0,
    progress INTEGER NOT NULL DEFAULT 0,
    step TEXT NOT NULL DEFAULT 'attente',
    output_name TEXT NOT NULL DEFAULT '',
    error TEXT,
    created_at TEXT NOT NULL,
    started_at TEXT,
    finished_at TEXT
);
CREATE INDEX IF NOT EXISTS idx_film_renders_queue ON film_renders(status, priority DESC, created_at);
CREATE INDEX IF NOT EXISTS idx_film_renders_film ON film_renders(film_id, created_at DESC);

CREATE TABLE IF NOT EXISTS film_render_events (
    render_id TEXT NOT NULL,
    at TEXT NOT NULL,
    step TEXT NOT NULL,
    detail TEXT
);
CREATE INDEX IF NOT EXISTS idx_film_render_events ON film_render_events(render_id);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);
