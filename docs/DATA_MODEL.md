# Modèle de Données — Motion Studio (SQLite / SQLx)

## 1. Principes d'Intégrité
- Identifiants stables : ULID / UUIDv7 textuels (`TEXT PRIMARY KEY`).
- Horodatages ISO-8601 UTC (`TEXT NOT NULL`).
- **Immutabilité des productions** : distinction stricte entre :
  1. `video_working_state` (état de travail mutable),
  2. `video_versions` (snapshot immuable numéroté `v1`, `v2`…),
  3. `renders` (artefact MP4/WebM immuable lié à une `video_version`),
  4. `jobs` (exécution asynchrone traçable avec statut, progression, erreurs).
- Aucun ancien rendu n'est jamais écrasé silencieusement.
- Mode SQLite `WAL` + `foreign_keys = ON` + migrations SQLx versionnées dans `crates/ms-db/migrations/` (`0001_init.sql`, `0002_video_engine.sql`, `0003_component_registry.sql`, `0004_observability.sql`).

## 2. Hiérarchie Métier & Tables Principales

### Workspaces & Projets
- `workspaces` (`id`, `name`, `slug`, `root_path`, `created_at`, `updated_at`)
- `projects` (`id`, `workspace_id`, `name`, `slug`, `description`, `compact_summary`, `summary_hash`, `created_at`, `updated_at`)
- `brand_kits` (`id`, `project_id`, `colors_json`, `typography_json`, `radii_json`, `motion_rules_json`, `updated_at`)
- `external_project_connections` (`id`, `project_id`, `local_path`, `framework`, `last_scan_at`, `tree_fingerprint`, `permissions_json`)
- `assets` (`id`, `project_id`, `scope` ['project'|'shared'], `kind`, `path`, `sha256`, `size_bytes`, `metadata_json`, `created_at`)

### Vidéos, Scènes & Productions
- `videos` (`id`, `project_id`, `title`, `fps`, `width`, `height`, `compact_summary`, `created_at`, `updated_at`)
- `storyboards` (`id`, `video_id`, `narrative_json`, `total_duration_frames`, `updated_at`)
- `scenes` (`id`, `video_id`, `order_index`, `name`, `template_id`, `duration_frames`, `config_json`, `content_hash`, `updated_at`)
- `video_versions` (`id`, `video_id`, `version_number`, `snapshot_json`, `snapshot_hash`, `created_by`, `created_at`) — **immuable**
- `jobs` (`id`, `workspace_id`, `project_id`, `video_id`, `version_id`, `kind`, `profile`, `status`, `progress_pct`, `error_text`, `started_at`, `finished_at`)
- `renders` (`id`, `job_id`, `version_id`, `profile`, `output_path`, `size_bytes`, `duration_ms`, `avg_fps`, `peak_ram_mb`, `sha256`, `created_at`) — **immuable**
- `project_history` (`id`, `project_id`, `entity_type`, `entity_id`, `action`, `diff_json`, `actor`, `created_at`)

### Bibliothèques Partagées & Intelligence Composants
- `shared_templates` (`id`, `name`, `category`, `version`, `schema_json`, `entry_path`, `created_at`)
- `shared_components` (`id`, `name`, `version`, `category`, `props_schema_json`, `dependencies_json`, `confidence_score`, `reference_capture_path`, `created_at`)
- `component_adapters` (`id`, `component_id`, `project_id`, `adapter_path`, `status` ['proposed'|'validated'|'rejected'], `created_at`)
- `global_animation_library` (`id`, `name`, `engine` ['gsap'|'motion'|'three'|'lottie'], `preset_json`, `created_at`)

### Observabilité & Sessions Agents
- `metric_samples` (`id`, `ts`, `scope`, `workspace_id`, `project_id`, `job_id`, `cpu_pct`, `ram_mb`, `gpu_pct`, `vram_mb`, `disk_io_kb`, `net_io_kb`)
- `metric_rollups` (`bucket_ts`, `granularity` ['1m'|'1h'], `scope`, `avg_cpu`, `max_ram_mb`, `avg_api_ms`, `renders_ok`, `renders_err`)
- `agent_sessions` (`id`, `agent_name`, `workspace_id`, `project_id`, `mcp_calls`, `bytes_returned`, `tokens_in`, `tokens_out`, `started_at`, `ended_at`)
- `optimization_recommendations` (`id`, `project_id`, `video_id`, `severity`, `problem`, `evidence_json`, `solution`, `estimated_gain`, `status`, `created_at`)

## File des films (migration 0005)

| Table | Rôle |
| --- | --- |
| `film_renders` | Un rendu demandé par le portail ou l'IA : film, qualité, priorité, état, progression, erreur, vidéo produite |
| `film_render_events` | Les étapes d'un rendu et leur heure |
| `settings` | Espace de travail, pause, nombre de rendus simultanés |

## Le direct (migration 0006)

| Table | Rôle |
| --- | --- |
| `ai_activity` | Ce que fait l'IA : heure, programme, outil, film, mots cherchés, éléments touchés, réussite |
| `film_renders.scene` | La scène en cours de dessin |

Les remarques de la personne sont dans le dossier du film (`retours.json`), pas en base : elles voyagent avec lui.

Les films eux-mêmes ne sont pas en base : le dossier du projet est la seule vérité.
