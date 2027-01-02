# Data Model: Motion Studio (SQLite / SQLx)

## 1. Integrity Principles
- Stable identifiers: textual ULID / UUIDv7 (`TEXT PRIMARY KEY`).
- ISO-8601 UTC timestamps (`TEXT NOT NULL`).
- **Immutability of productions**: strict distinction between:
  1. `video_working_state` (mutable working state),
  2. `video_versions` (immutable snapshot numbered `v1`, `v2`…),
  3. `renders` (immutable MP4/WebM artefact linked to a `video_version`),
  4. `jobs` (traceable asynchronous execution with status, progress, errors).
- No old render is ever silently overwritten.
- SQLite `WAL` mode + `foreign_keys = ON` + versioned SQLx migrations in `crates/ms-db/migrations/` (`0001_init.sql`, `0002_video_engine.sql`, `0003_component_registry.sql`, `0004_observability.sql`).

## 2. Business Hierarchy & Main Tables

### Workspaces & Projects
- `workspaces` (`id`, `name`, `slug`, `root_path`, `created_at`, `updated_at`)
- `projects` (`id`, `workspace_id`, `name`, `slug`, `description`, `compact_summary`, `summary_hash`, `created_at`, `updated_at`)
- `brand_kits` (`id`, `project_id`, `colors_json`, `typography_json`, `radii_json`, `motion_rules_json`, `updated_at`)
- `external_project_connections` (`id`, `project_id`, `local_path`, `framework`, `last_scan_at`, `tree_fingerprint`, `permissions_json`)
- `assets` (`id`, `project_id`, `scope` ['project'|'shared'], `kind`, `path`, `sha256`, `size_bytes`, `metadata_json`, `created_at`)

### Videos, Scenes & Productions
- `videos` (`id`, `project_id`, `title`, `fps`, `width`, `height`, `compact_summary`, `created_at`, `updated_at`)
- `storyboards` (`id`, `video_id`, `narrative_json`, `total_duration_frames`, `updated_at`)
- `scenes` (`id`, `video_id`, `order_index`, `name`, `template_id`, `duration_frames`, `config_json`, `content_hash`, `updated_at`)
- `video_versions` (`id`, `video_id`, `version_number`, `snapshot_json`, `snapshot_hash`, `created_by`, `created_at`): **immutable**
- `jobs` (`id`, `workspace_id`, `project_id`, `video_id`, `version_id`, `kind`, `profile`, `status`, `progress_pct`, `error_text`, `started_at`, `finished_at`)
- `renders` (`id`, `job_id`, `version_id`, `profile`, `output_path`, `size_bytes`, `duration_ms`, `avg_fps`, `peak_ram_mb`, `sha256`, `created_at`): **immutable**
- `project_history` (`id`, `project_id`, `entity_type`, `entity_id`, `action`, `diff_json`, `actor`, `created_at`)

### Shared Libraries & Component Intelligence
- `shared_templates` (`id`, `name`, `category`, `version`, `schema_json`, `entry_path`, `created_at`)
- `shared_components` (`id`, `name`, `version`, `category`, `props_schema_json`, `dependencies_json`, `confidence_score`, `reference_capture_path`, `created_at`)
- `component_adapters` (`id`, `component_id`, `project_id`, `adapter_path`, `status` ['proposed'|'validated'|'rejected'], `created_at`)
- `global_animation_library` (`id`, `name`, `engine` ['gsap'|'motion'|'three'|'lottie'], `preset_json`, `created_at`)

### Observability & Agent Sessions
- `metric_samples` (`id`, `ts`, `scope`, `workspace_id`, `project_id`, `job_id`, `cpu_pct`, `ram_mb`, `gpu_pct`, `vram_mb`, `disk_io_kb`, `net_io_kb`)
- `metric_rollups` (`bucket_ts`, `granularity` ['1m'|'1h'], `scope`, `avg_cpu`, `max_ram_mb`, `avg_api_ms`, `renders_ok`, `renders_err`)
- `agent_sessions` (`id`, `agent_name`, `workspace_id`, `project_id`, `mcp_calls`, `bytes_returned`, `tokens_in`, `tokens_out`, `started_at`, `ended_at`)
- `optimization_recommendations` (`id`, `project_id`, `video_id`, `severity`, `problem`, `evidence_json`, `solution`, `estimated_gain`, `status`, `created_at`)

## Film queue (migration 0005)

| Table | Role |
| --- | --- |
| `film_renders` | A render requested from the window or by the AI: film, quality, priority, state, progress, error, video produced |
| `film_render_events` | The steps of a render and their time |
| `settings` | Workspace, pause, number of simultaneous renders |

## Live activity (migration 0006)

| Table | Role |
| --- | --- |
| `ai_activity` | What the AI does: time, program, tool, film, words searched, items touched, success |
| `film_renders.scene` | The scene being drawn |

The person's remarks are in the film's folder (`retours.json`), not in the database: they travel with it.

The films themselves are not in the database: the project folder is the only truth.

## Media library (migration 0007)

| Table | Role |
| --- | --- |
| `media_assets` | Imported and captured media metadata per project (`id`, `project_id`, `kind`, `filename`, `rel_path`, `sha256`, `size_bytes`, `duration_sec`, `width`, `height`, `has_video`, `has_audio`, `source_kind`, `created_at`), indexed on `(project_id, sha256)` (`crates/ms-db/src/media.rs`) |
