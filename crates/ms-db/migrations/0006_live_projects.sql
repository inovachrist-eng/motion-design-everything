-- What a project shows while it is made: the scene being drawn, and what the AI does.
ALTER TABLE film_renders ADD COLUMN scene TEXT NOT NULL DEFAULT '';

CREATE TABLE IF NOT EXISTS ai_activity (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ms INTEGER NOT NULL,
    client TEXT NOT NULL DEFAULT '',
    tool TEXT NOT NULL,
    film_id TEXT,
    words TEXT NOT NULL DEFAULT '',
    items TEXT NOT NULL DEFAULT '[]',
    ok INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS idx_ai_activity_film ON ai_activity(film_id, id DESC);
