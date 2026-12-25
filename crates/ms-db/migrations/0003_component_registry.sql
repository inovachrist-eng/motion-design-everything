CREATE TABLE IF NOT EXISTS shared_components (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    version TEXT NOT NULL DEFAULT '1.0.0',
    category TEXT NOT NULL,
    props_schema_json TEXT NOT NULL DEFAULT '[]',
    dependencies_json TEXT NOT NULL DEFAULT '[]',
    confidence_score INTEGER NOT NULL DEFAULT 0,
    source_projects_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS component_adapters (
    id TEXT PRIMARY KEY NOT NULL,
    component_id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    adapter_path TEXT NOT NULL,
    token_mapping_json TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'proposed',
    created_at TEXT NOT NULL,
    FOREIGN KEY (component_id) REFERENCES shared_components(id) ON DELETE CASCADE,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_shared_components_category ON shared_components(category);
CREATE INDEX IF NOT EXISTS idx_adapters_component ON component_adapters(component_id);
