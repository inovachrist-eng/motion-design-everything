# MCP Server Specification: Motion Studio

## 1. Technical Choice
- Implemented in `apps/mcp-server` with the official TypeScript SDK (`@modelcontextprotocol/sdk`).
- Supported transports: `stdio` (priority for local agents, directly executable under Node 24 through `--experimental-strip-types` with Windows `pathToFileURL`) and local Streamable HTTP.
- Strict validation of inputs through `packages/shared-schemas` (Zod).
- Thin client of `ms-api` (`http://127.0.0.1:PORT`): no business logic duplicated.

## 2. Token Optimisation Rules
- **Compact responses**: all lists return only `(id, name, status, updated_at)` with pagination (`limit` default = 20, max = 100).
- **Reference identifiers**: never a full dump of scenes, logs or trees in a tool response.
- **Resources on demand**:
  - `motion://workspace/{id}/summary`
  - `motion://project/{id}/summary`
  - `motion://video/{id}/storyboard`
  - `motion://registry/components/index`
  - `motion://skills/registry`
- **Guided prompts**: `produce-video`, `analyze-external-project`, `diagnose-render-regression`.

## 3. Catalogue of Tools by Domain (Progressive Rollout)

### Phase 6 Core (priority: complete production workflow)
- **Workspace**: `list_workspaces`, `get_workspace`, `create_workspace`
- **Projects**: `list_projects`, `create_project`, `connect_external_project`, `inspect_project`, `get_project_context`
- **Videos**: `create_video`, `list_videos`, `get_video_context`, `duplicate_video`
- **Scenes**: `create_scene`, `update_scene`, `reorder_scenes`, `validate_scene`
- **Production**: `create_storyboard`, `preview_video`, `render_video`, `render_html_video`, `render_artistique_video`, `render_mde_project` (a `film.mdsl`, with Playwright web captures, Tailwind v4 3D, FFmpeg `xfade` transitions and parallel render `--concurrency 3`), `cancel_render`, `get_render_status`
- **Web & Media Explorer**: `capture_webpage` (Playwright-Core on the system's Chrome, full-page captures for the 3D `browser-tour`), `web_search` and `read_webpage` (Wikipedia, or the whole web with `BRAVE_SEARCH_API_KEY`), `search_stock_media` and `download_media` (Commons, Openverse, Pexels with `PEXELS_API_KEY`; licence reread and record written). Only public machines can be reached: see `packages/mde-web`
- **Voiceover / TTS**: `list_voices`, `generate_voiceover` (modes `edge-neural` human, free, 40+ languages, `local-offline`, and `external` OpenAI/ElevenLabs)

### Extension Phase 6+ / 7
- **Assets**: `list_assets`, `import_asset`, `analyze_asset`
- **Components**: `search_components`, `analyze_component_similarity`, `propose_component`, `generate_component`, `validate_component`
- **History**: `list_versions`, `compare_versions`, `list_renders`, `get_render_artifact`
- **Monitoring**: `get_system_metrics`, `get_project_metrics`, `compare_performance`, `generate_optimization_report`
- **Skills**: `list_skills`, `get_skill`, `validate_skill`

## 4. Security, Permissions & Resilience
- Strict path control through the `ms-core` allowlist.
- Configurable timeouts per tool + cancellation support (`AbortSignal` → `cancel_render`).
- Structured logging of each MCP call (tool, duration, response size, success/error) in `agent_sessions`.
- Every tool is listed with its class in `schemas/mcp-tools.txt` (`free`, `note`, `ask`): the window asks before a tool that is not there (`crates/ms-agents/src/permis.rs`), and `tools-list.test.ts` fails when a tool is added to the server without its line.
- `analyze_fft` writes its spectrum only in a `.json` of data (`donnees/audio-fft.json` by default): never `film.json`, `film.mdsl`, the promises or what the program keeps (`refuseWhatIsNotWritten`).
- `project_read` and `project_write` refuse program-generated files (`film.json`, `film.old-*.json`, `.film.json.sha256`, and `<name>.` variants), including Windows `:stream` ADS suffixes and trailing dots/spaces (`isProgramFile`).
- `project_write` runs `tsc --noEmit` on written `.ts`/`.tsx` files when TypeScript is installed, returning line/column errors cleanly inside `ts_errors` and `film.errors`.
- `atelier_search` returns validated library items by default; pass `include_candidates: true` to explore ungeneralized `candidat` prototypes.
- `preview_audio` analyzes audio tracks without rendering video; `remux_audio` swaps audio into an existing MP4 via `-c:v copy` without re-rendering frames.
- Essential film QA tools (`preview_audio`, `remux_audio`, `check_film_sound`, `audit_mp4_output`, `search_icons`) are exposed directly in light mode (`FOR_A_FILM`).
- Light mode: a family opened with `more_tools` keeps its own 3-hour expiry timestamp across a restart of the server (`mcp-families.json` in the data folder; unlocking another family does not extend earlier ones, and expired or future clock-skew timestamps are pruned), then closes by itself. Kept for ever, it gave every later film all the tools at each question.


## MDE v5 Agent-First Extensions
- **Discovery & Components**: `discover_components` (`detail: compact|standard|full`), `get_component_spec`, Resource `motion://registry/components` and `motion://capabilities/artistique`.
- **Checking**: `validate_mde`. These tools take a `film.mdsl` and nothing else. The ones that edited or migrated a film in JSON (`patch_mde_scene`, `patch_mde_element`, `update_mde_timeline`, `apply_patch`, `rollback_mde_revision`, `refine_mde_scene`, `autofix_mde`, `upsert_chapter`, `migrate_mde_v5_to_v6`) are gone: `project_write` with `edits` corrects the text, and keeps the former one.
- **Quality & Asynchronous Render**: `preview_mde_scenes`, `inspect_mde_visual` (Level 3 DOM), `audit_mp4_output` (Level 4 FFprobe), `render_mde_project` (async), `get_mde_render_status`, `cancel_mde_render`.
- **MCP-First Pipeline MDE v5 (3-file DI, LayoutRegistry, blocking validation)**:
  - `init_video_vision`: creates `film.mdsl` and its `tokens.json`, suited to the brief (zero `.ts` editing).
  - `discover_layouts`: queries the `LayoutRegistry` by intent or family (`editorial-2d`, `cinema-media`, `spatial-3d`, `code-terminal`, `data-viz`, `web-capture`).
  - `validate_mde_strict`: blocking validation before the render (`DUPLICATE_SCENE_TITLE`, `DUPLICATE_VOICEOVER`, `META_PROMPT_LEAK`, `ORPHAN_IMPORT`, `LONG_SCENE_MISSING_CUES` > 6 s, `OFF_TOKEN_COLOR`, `VISUAL_MONOTONY`).
  - `render_contact_sheet`: generates 1 PNG per scene (`--preview-only`) for a mandatory visual inspection before the 1080p render.
  - `build_contact_sheet`: assembles the preview PNGs into a single grid `contact-sheet.png` with pure FFmpeg (`scripts/contact-sheet.mjs`, zero Python dependency).
  - `list_style_packs` + resource `motion://style-packs`: exposes 6 Style Packs (`mapper-tech`, `editorial-paper`, `dark-studio-3d`, `product-keynote`, `warm-documentary`, `oxide-terminal`) usable through `init_video_vision(style_pack=...)`.
  - **Autopilot for light models (v5.4)**: `list_templates` (`motion://templates`), `create_from_template` (6 complete templates), `add_scene_by_intent` (5-field API), `produce_video_pipeline` (all-in-one `validate → contact-sheet → render`), and a compact `next_step` rail in the key responses.
  - **Variants**: `expand_mde_variants` (`16:9`/`9:16`/`1:1` + `i18n`), working on the compiled film. The JSON schema `schemas/mde-v6.schema.json` stays with the engine: no resource serves it to an AI, which writes `film.mdsl`. Cinema documentary support: `narrationMode` (`voiceover|silent|clip-audio`), `clipAudio` (FFmpeg ducking), `trimStart`/`playbackRate`/`loop` on `<video>`, `leadInSec`/`tailSec` per scene, and multi-act `soundbeds[]`. Vector & multi-voice support (v6.2): `kinetic-text`, `character-stage` (SVG rig + lip-sync `generateMouthCues`), `characters`, `dialogue[]`, `scene.voice`, and a self-sizing LRU cache.
  - `audit_mp4_output(deep=true)`: runs `silencedetect`, `ebur128` (LUFS) and `freezedetect` in pure FFmpeg.
  - Resource `motion://llms.txt`: exposes the quick index `llms.txt` (< 50 lines) for the instant onboarding of AI agents.
  - `extract_video_audio`: extracts the 48 kHz audio + analysis of the vocal pauses of a reference video.
  - `search_icons`: search in the 3-level icon library (`simple-icons`, `lucide`, Iconify cache). `shiki` and `simple-icons` are declared in `apps/mcp-server/package.json` for the isolated CI typecheck/test.

## Projects and workspace

A project is a folder. These tools go through the local API: the window and the AI see the same projects and the same queue.

**An AI that has neither the code nor a terminal must be able to make a whole film with these tools alone.** This is the rule by which a tool is judged. The server gives the short path at connection (`instructions`): `project_create` → `atelier_use` → `project_write` → `project_preview` → `project_render` → `project_render_status` → `atelier_save`. `agent-bench.mjs prepare … --mcp-only` checks it with an AI deprived of the repository. With `--package`, its folder is outside the repository. On GitHub, `check-package.mjs` refuses a built program whose MCP does not give the skill's method, one of its pages, or the critique questions.

| Tool | Role |
| --- | --- |
| `workspace` | Read or change the folder where projects are born; also says which version answers, from which folder, and warns if two copies of the program are getting mixed up |
| `project_create` | Create the folder of a project, with a `film.mdsl` still without a scene; also returns the essentials in ten lines, the person's tastes and the closest entries of the atelier, or "nothing close" |
| `project_write` | Write or correct several files in one call, all or nothing. `film.mdsl` is the only source of a film: it is compiled at once, and its errors come with their line, the rule of each kind of error under `rules`, and a `next` that points to the "Start here" section of `get_skill "mde/film-mdsl"`; when the render would refuse the film, `at` gives the lines to correct (found by the Rust checker; `validate.ts` still decides). **Writing `film.json` is refused**: the program makes it. The promises of the person in `film.promises.mdsl` are checked too, and writing that file is refused. Text, code and shaders (`.wgsl`, `.glsl`) are accepted. The previous state stays in `tmp/avant/`. `sorties/` and any path outside the project are refused |
| `project_read` | Read a text or see a picture of the project |
| `project_preview` | Check then **see** the film: defaults to `quality: "fast"` (`draft` profile), samples `--preview-multi` merged with scene `cue` times (or `at_pct`), cleans stale PNGs in `tmp/apercu/`, and returns 3D frustum, blown-out white, and DOM text-collision `warnings`. `around` returns twelve consecutive frames, to judge a gesture |
| `project_geo` | Offline GeoJSON / Overpass projection to local metric coordinates `[x, z]` (`cos(lat0)`), scaled to `size_m`, Ramer-Douglas-Peucker simplification (`tolerance_m`), written as JSON and/or WGSL |
| `project_list`, `project_get` | List the projects, read a project (`tmp/` and `partage/` are excluded from `files`) |
| `project_open` | Put a project on the screen of the person, in its own tab |
| `project_render` | Put a project in the queue. Here as everywhere, the project is understood as `id`, `project` or `project_id` |
| `project_render_status` | Follow or stop a render; `wait_sec` (cap `110–150` recommended) avoids repeated calls, and a finished render (`status: "done"`) arrives once with twelve frames of the video, the `Deliver` chapter, and the list of unrated atelier items to rate |
| `project_share` | Light copy of a finished video, in `partage/`: 10 MB by default, the original stays whole |
| `project_export` | GIF, MP4 (as it is or under a size) or the whole project as a zip, in `partage/`: `wait_sec` up to `150` (`110` recommended), tells how far it is, stops on demand, says what went wrong |
| `check_film_sound` | Before the render: each sound at its second (where it hits), the cuts, and notes: a sound too close to a cut, too many strong sounds, music over the voice, an atelier id that does not exist. Follows `direction.genre` |
| `sound_find` | Search a sound: the atelier and the free catalogues (Openverse, Wikimedia Commons, CC0 and CC BY only) every time. Openverse is asked at most 20 times a minute, 200 a day |
| `sound_keep` | Take a sound found by `sound_find` into the atelier: download, 48 kHz WAV, loudness and second of the hit measured, licence card, `atelier_save`, then the `cue` line to write |
| `sound_make` | Make a sound effect missing from the catalogues with ElevenLabs (`ELEVENLABS_API_KEY`), credited as generated |
| `check_sound` | Check a sound without hearing it: volume, peak, silences, cut-off ending, shape digits, `sub_bass_db`, `low_hits`, `high_hits`, `sync_warnings` vs `film.json` cues/cuts, and `five_moments` to listen to |
| `project_prepare_video` | Prepare a video where the person films themselves: silences removed, real voice kept, passages of one scene, words placed, gridded sheet to locate the face, and a first `film.mdsl`. `install_hearing` adds the listening program (199 MB), only after the person's yes |
| `study_picture` | Take a still picture apart without drawing it again: subject cut out, silhouette, outline, inner lines, mesh, skeleton with angles, dominant colours with their share and place, enlarged details, empty places for a panel. Writes `medias/<name>/` with `etude.json`, and returns a ruled sheet to correct the cut |
| `study_video` | Measure a video the person likes: rhythm of the shots, colours, place of the text. Writes `donnees/style.json`. The look, never the content. What it teaches is kept with `atelier_save`, kind `skill` |
| `analyze_rhythm` | Tempo, beats and strong hits of a piece of music in the project |
| `verify_ai_edit` | Validate and sanitize an AI edit plan (cuts, shots, animations, SFX, `<= 70%` cut ratio, overlap trimming, silence snapping, known icon/effect checks, secret redaction) |
| `detect_silences` | Run the native Rust `ms-audio silences` binary on a project media file and return speech segments, silence intervals, and duration gain |
| `project_media` | List or import clips into a project `medias/` folder (indexed in SQLite via `GET/POST /api/films/{id}/media`, with direct folder fallback) |
| `project_apply_cuts` | Apply and persist montage cuts or detected silence ranges to `montage_cuts.json` (via `POST /api/films/{id}/cuts`, with direct folder fallback) |
| `sound_synth` | Generate one of the 8 procedural 48 kHz SFX (`pop`, `tic`, `boum`, `souffle`, `basse`, `impact`, `ding`, `declic`) into `<project>/sons/<name>.wav` via `ms-audio sfx` |
| `uv_atlas` | Generate a UV atlas for a triangle mesh via the native `ms-uv-atlas` binary (stdin/stdout JSON); returns compact metrics (`chartCount`, `fillRate`, `maxStretch`, `flippedTriangles`, `seamLength`, `runtimeMs`, `uvCount`, `faceCount`, `warnings`) and optionally writes full UV JSON to `outputPath`. Local HTTP counterpart: `POST /api/uv-atlas` (`compact: true` for stats only) |
| `mde_verify_scene_proof` | Verify deterministic scene proof budgets and canonical SHA-256 digest via `ms-scene-proof` (optionally compiling `mdsl` / `mdslPath` via `mde-lang` first). Family: `Scene 3D` (unlocked via `more_tools` in light mode). Local HTTP counterpart: `POST /api/scene-proof` |
| `mde_list_procedural_primitives` | List procedural fields, SDF primitives, heightmap tools, sea/shore solvers, and BSDF presets via `ms-procedural-world --list`. Family: `Scene 3D`. Local HTTP counterpart: `GET /api/procedural/primitives` |
| `mde_validate_physics_budget` | Estimate deterministic memory and CPU budgets for cloth, strand, and grid fluid simulations via `ms-physics --budget`. Family: `Scene 3D`. Local HTTP counterpart: `POST /api/physics/budget` |
| `session_hotspots` | Fetch resource-hungry functions, subsystem breakdown, CPU/RAM/VRAM peaks, and log diagnostics for a session (latest session by default) via `GET /api/sessions`, `GET /api/sessions/{id}/hotspots?scope={scope}`, and `GET /api/sessions/{id}/diagnostics`. Family: `Diagnostics` (unlocked via `more_tools` in light mode) |
| `studio_state` | Read or persist the Studio view state (`GET/PUT /api/studio/state`) |

In the downloaded software, the server is one file: `scripts/regroupe-serveur.mjs` puts its 360 files in `apps/mcp-server/src/serveur.mjs`, and `index.ts` keeps its place because the AI programs already connected start it. Playwright, the logos and esbuild are read when they serve. In the repository, nothing changes.

In the downloaded software, the server takes the program's FFmpeg, Node and browser (`/api/system`): the person has nothing to install. `check-package.mjs` checks this with an empty PATH, right up to the pictures returned to the AI.

**The method arrives at the right time**, without being asked for, read from the `mde` skill itself (`skills-loader.ts`):

| Moment | What the AI receives |
| --- | --- |
| `project_create` | The essentials in ten lines, the person's tastes, and the page to ask for next |
| `get_skill` with `mde/methode`, once | Deciding, the vision, the tastes, the honesty rules, the page `mde/film`, the list of the other pages |
| `project_preview` | The pictures and the five critique questions, then a simple reminder at the following previews |
| `project_render_status`, film finished | The pictures of the film and how to deliver it |

The tastes come from the `VISION.md` at the root of the workspace, otherwise from the repository's. The rest is asked for with `get_skill` (`mde/recit`, `mde/camera`…).

Each tool first says its family, in brackets (`[Film]`, `[Atelier]`, `[Method]`, `[Sound]`…): an AI knows which ones to look at (`families.ts`). In light mode (`MDE_OUTILS=film`), `more_tools({ family })` unlocks additional tools and returns their parameter schemas (`schemas`) alongside `added`. A page requested through the MCP loses its file links and what is only useful with the repository.

An overloaded computer is not an error of the film: `project_preview` waits for the page, then says so clearly and advises fewer scenes.

### Atelier

A linked memory, shared by all the projects. The lists are short: the AI opens in full only what interests it.

| Tool | Role |
| --- | --- |
| `atelier_search` | Search before creating; returns a few entries at most and the reason for each |
| `atelier_read` | Read an entry in full: instructions, files, links, history |
| `atelier_use` | Copy one or several items (`ids`) and what they need into a project. Returns `scene`, a text ready for `film.mdsl`, and `settings` |
| `project_remarks` | Read what the person pointed at on the picture (second, place, words), then answer each remark |
| `atelier_save` | Keep or improve an item, with its conditions, its limits and its proof; the old version is kept. A component without `reglages.json` is refused |
| `atelier_feedback` | Say whether the item gave a good result |
| `atelier_tidy` | Find duplicates, broken links and items never used, or archive |

`preview_mde_scenes` returns `sheet`, a single light picture with all the requested moments (`at`).

`get_skill` also opens a page of a guide: `mde/film`, `mde/recit`, `mde/medias`…

### Sound tools & permissions (0.7.4)

- `check_film_sound` compiles `film.mdsl` via `compileFilm(root)` before inspecting the film sound, returns compiler errors verbatim, and returns the `missing()` message when `film.mdsl` is absent instead of throwing `ENOENT`.
- Permission policy (`crates/ms-agents/src/permis.rs`): `sound_make` requires confirmation (`Demande`) because it spends ElevenLabs credits; `sound_keep` and `sound_find` are logged (`Note`) like `download_media`.

### Reliability & token reductions (0.7.6)

- `atelier_use` deduplicates shared transitive `needs` into `shared_needs`.
- `atelier_feedback` supports batch `{ items: [...] }` and returns compact `{ ok, id, state }` or `{ ok, results }`.
- `sound_find` returns compact atelier metadata; `project_get` supports `include_files` (default `false`, collapsing `atelier/*`).
- `project_render_status` and `project_export` cap `wait_sec` at `150 s` (recommended `110 s`) with compact progress fields.
- `check_sound` removes the 16-hit cap (512 max), detects `t = 0.0 s` hits, checks true peak `> -1.0 dBTP`, and includes per-scene `cues`.
- `GET /api/videos/{video_id}/compare` falls back to modern `film_renders` when no legacy `videos` row exists.
- Starter atelier components, scripts, styles, prop keys, and gesture values use canonical English IDs only; legacy French aliases are rejected with the canonical English name.
- `GET /api/catalog` serves the built-in curated studio assets catalog (16 font pairings, 15 physical PBR material presets, 12 HDRI lighting presets, and CC0 SFX/WAV stem metadata), supporting optional `?kind=fonts|pbr|hdri|audio&q=...` filtering.

### Brand Packs REST API (0.7.7)

- `GET /api/brands`: lists the four built-in starter Brand Packs (`tech-dark`, `editorial-light`, `saas-clean`, `luxury-gold`) plus custom packs stored under `<data_dir>/brands/<id>.json`.
- `GET /api/brands/{id}`: returns the Brand Pack along with its generated English MDSL `mdsl_direction` block (`direction { ... }`).
- `POST /api/brands`: validates (strict slug ID, hex palette colors, safe typography names) and persists a custom Brand Pack; refuses overwriting built-in packs with HTTP `400`.
- `DELETE /api/brands/{id}`: deletes a custom Brand Pack; refuses deleting built-in packs with HTTP `400` and rejects path-traversal IDs with HTTP `400`.

### Token Economy & `studio_presets` (0.7.7)

- `studio_presets` (`FOR_A_FILM` light mode, `free` in `schemas/mcp-tools.txt`): compact tool querying `/api/brands` (`kind: 'brands'`) or `/api/catalog` (`kind: 'fonts' | 'pbr' | 'hdri' | 'audio'`) with optional `query` and `limit` (default `8`, max `20`).
- Light-mode descriptions (`MDE_OUTILS=film`) are tightened to cut per-turn prompt overhead while preserving required semantics.
- Permanent CI guard in `apps/mcp-server/src/server.test.ts` enforces `MDE_OUTILS=film` tool count `<= 34` and caps total serialized tool names, descriptions, and parameter names.
