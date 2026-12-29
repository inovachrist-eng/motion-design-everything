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
- **Production**: `create_storyboard`, `preview_video`, `render_video`, `render_html_video`, `render_artistique_video`, `render_mde_project` (`.mde.json` V4 format with DI, Playwright web captures, Tailwind v4 3D, FFmpeg `xfade` transitions and parallel render `--concurrency 3`), `cancel_render`, `get_render_status`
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


## MDE v5 Agent-First Extensions
- **Discovery & Components**: `discover_components` (`detail: compact|standard|full`), `get_component_spec`, Resource `motion://registry/components` and `motion://capabilities/artistique`.
- **Differential & Transactional Editing**: `validate_mde`, `patch_mde_scene`, `patch_mde_element`, `update_mde_timeline`, `apply_patch` (`expected_revision` + `REVISION_CONFLICT`), `rollback_mde_revision`.
- **Quality & Asynchronous Render**: `preview_mde_scenes`, `inspect_mde_visual` (Level 3 DOM), `audit_mp4_output` (Level 4 FFprobe), `render_mde_project` (async), `get_mde_render_status`, `cancel_mde_render`.
- **MCP-First Pipeline MDE v5 (3-file DI, LayoutRegistry, blocking validation)**:
  - `init_video_vision`: creates the 3-file scaffold (`vision.mde.json` + `tokens.mde.json` + `storyboard.mde.json`) suited to the brief (zero `.ts` editing).
  - `discover_layouts`: queries the `LayoutRegistry` by intent or family (`editorial-2d`, `cinema-media`, `spatial-3d`, `code-terminal`, `data-viz`, `web-capture`).
  - `upsert_chapter`: writes a modular chapter in `chapters/`, merges it into `storyboard.mde.json` and runs `validate_mde_strict` immediately.
  - `validate_mde_strict`: blocking validation before the render (`DUPLICATE_SCENE_TITLE`, `DUPLICATE_VOICEOVER`, `META_PROMPT_LEAK`, `ORPHAN_IMPORT`, `LONG_SCENE_MISSING_CUES` > 6 s, `OFF_TOKEN_COLOR`, `VISUAL_MONOTONY`).
  - `render_contact_sheet`: generates 1 PNG per scene (`--preview-only`) for a mandatory visual inspection before the 1080p render.
  - `build_contact_sheet`: assembles the preview PNGs into a single grid `contact-sheet.png` with pure FFmpeg (`scripts/contact-sheet.mjs`, zero Python dependency).
  - `refine_mde_scene`: fast loop on 1 scene (patch + `validate_mde_strict` + re-capture `--only-scenes` + regeneration of `contact-sheet.png`).
  - `list_style_packs` + resource `motion://style-packs`: exposes 6 Style Packs (`mapper-tech`, `editorial-paper`, `dark-studio-3d`, `product-keynote`, `warm-documentary`, `oxide-terminal`) usable through `init_video_vision(style_pack=...)`.
  - **Autopilot for light models (v5.4)**: `list_templates` (`motion://templates`), `create_from_template` (6 complete templates), `add_scene_by_intent` (5-field API), `autofix_mde` (deterministic repair + `autoDirector`), `produce_video_pipeline` (all-in-one `autofix → validate → contact-sheet → render`), and a compact `next_step` rail in the key responses.
  - **MDE v6 format**: `migrate_mde_v5_to_v6` (unified payload `scene.content`), `expand_mde_variants` (`16:9`/`9:16`/`1:1` + `i18n`), and resource `motion://schema/v6` (`schemas/mde-v6.schema.json`). Cinema documentary support: `narrationMode` (`voiceover|silent|clip-audio`), `clipAudio` (FFmpeg ducking), `trimStart`/`playbackRate`/`loop` on `<video>`, `leadInSec`/`tailSec` per scene, and multi-act `soundbeds[]`. Vector & multi-voice support (v6.2): `kinetic-text`, `character-stage` (SVG rig + lip-sync `generateMouthCues`), `characters`, `dialogue[]`, `scene.voice`, and a self-sizing LRU cache.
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
| `project_create` | Create the folder of a project; also returns the essentials in ten lines, the person's tastes and the closest entries of the atelier, or "nothing close" |
| `project_write` | Write or correct several files in one call, all or nothing; returns the errors of film.json. A `film.mdsl` is compiled into `film.json` first, its errors given with their line, the rule of each kind of error under `rules`, and a `next` that points to the "Start here" section of `get_skill "mde/film-mdsl"`; when the render would refuse the film, `at` gives the lines of `film.mdsl` to correct (found by the Rust checker; `validate.ts` still decides); the promises of the person in `film.promises.mdsl` are checked too, and writing that file is refused; a hand edit of `film.json` is then refused. Text, code and shaders (`.wgsl`, `.glsl`) are accepted. The previous state stays in `tmp/avant/`. `sorties/` and any path outside the project are refused |
| `project_read` | Read a text or see a picture of the project |
| `project_preview` | Check then **see** the film: a single picture with all the requested moments, each with its scene and its second. `around` returns twelve consecutive frames, to judge a gesture |
| `project_list`, `project_get` | List the projects, read a project |
| `project_open` | Put a project on the screen of the person, in its own tab |
| `project_render` | Put a project in the queue. Here as everywhere, the project is understood as `id`, `project` or `project_id` |
| `project_render_status` | Follow or stop a render; `wait_sec` avoids repeated calls, and a finished render arrives with twelve frames of the video and the list of atelier items to rate |
| `project_share` | Light copy of a finished video, in `partage/`: 10 MB by default, the original stays whole |
| `project_export` | GIF, MP4 (as it is or under a size) or the whole project as a zip, in `partage/`: tells how far it is, stops on demand, says what went wrong |
| `check_sound` | Check a sound without hearing it: volume, peak, silences, cut-off ending, and its shape in digits from 0 to 9 |
| `project_prepare_video` | Prepare a video where the person films themselves: silences removed, real voice kept, passages of one scene, words placed, gridded sheet to locate the face, and a first film.json. `install_hearing` adds the listening program (199 MB), only after the person's yes |
| `study_picture` | Take a still picture apart without drawing it again: subject cut out, silhouette, outline, inner lines, mesh, skeleton with angles, dominant colours with their share and place, enlarged details, empty places for a panel. Writes `medias/<name>/` with `etude.json`, and returns a ruled sheet to correct the cut |
| `study_video` | Measure a video the person likes: rhythm of the shots, colours, place of the text. Writes `donnees/style.json`. The look, never the content. What it teaches is kept with `atelier_save`, kind `skill` |
| `analyze_rhythm` | Tempo, beats and strong hits of a piece of music in the project |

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

Each tool first says its family, in brackets (`[Film]`, `[Atelier]`, `[Method]`, `[Sound]`…): none is removed, but an AI knows which ones to look at (`families.ts`). A page requested through the MCP loses its file links and what is only useful with the repository.

An overloaded computer is not an error of the film: `project_preview` waits for the page, then says so clearly and advises fewer scenes.

### Atelier

A linked memory, shared by all the projects. The lists are short: the AI opens in full only what interests it.

| Tool | Role |
| --- | --- |
| `atelier_search` | Search before creating; returns a few entries at most and the reason for each |
| `atelier_read` | Read an entry in full: instructions, files, links, history |
| `atelier_use` | Copy one or several items (`ids`) and what they need into a project. Returns `scene`, ready for film.json, and `settings` |
| `project_remarks` | Read what the person pointed at on the picture (second, place, words), then answer each remark |
| `atelier_save` | Keep or improve an item, with its conditions, its limits and its proof; the old version is kept. A component without `reglages.json` is refused |
| `atelier_feedback` | Say whether the item gave a good result |
| `atelier_tidy` | Find duplicates, broken links and items never used, or archive |

`preview_mde_scenes` returns `sheet`, a single light picture with all the requested moments (`at`).

`get_skill` also opens a page of a guide: `mde/film`, `mde/recit`, `mde/medias`…
