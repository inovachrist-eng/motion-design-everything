# Changelog

All notable changes to **Motion Studio** are documented in this file.

## [0.7.8]

### Added
- **Capture, Clip Import & Media Library (`ms-films::capture`, `ms-db::media`, `ms-app::capture_ui`).** Screen/camera capture session model with pause-excluding monotonic clock, clamped normalized cursor tracking, safe take paths (`prise-camera.mkv` / `prise-ecran.mkv`), interrupted-take recovery, OS-specific FFmpeg capture command builder and device parser, SHA-256 clip import via `library::bring`, atomic `CreatorProfile` persistence, SQLite `media_assets` table (migration `0007_media_library.sql`), and native `egui` capture/import panel wired into `accueil.rs`.
- **Native Silence Detection & Montage Engine (`ms-audio::silence`, `ms-films::montage`, `ms-app::frise`, `mde-web/timeline-silences`).** Rust port of adaptive energy/percentile voice activity detection with mouse-click rejection, interval algebra, voice level equalization, `ms-audio silences` CLI (`--finesse` / `--threshold-db`, `--margin`, `--join` / `--min-silence`, `--min-speech`), `MontageTimeline` planning and persistence (`RenderQueue::apply_montage_cuts`), silence-span rendering and toggle on the timeline (`frise.rs`), and TypeScript projection/CLI bridge.
- **Procedural SFX Bank, Video Style Presets, 2D Overlays & Scene Bridge (`ms-audio::sfx_bank`, `ms-style::presets`, `ms-2d::overlays`, `ms-scene::overlay_bridge`, `packages/artistique`).** 48 kHz procedural synthesis for 8 builtin effects (`pop`, `tic`, `boum`, `souffle`, `basse`, `impact`, `ding`, `declic`), parametric recipes with similarity/fingerprinting, pitch-shift and round-robin variant families, 36 named sounds catalog, `ms-audio sfx` CLI, 6 video style presets (`mots_cles`, `editorial`, `podcast`, `annonce`, `cinetique`, `karaoke`), native `ms-2d` text overlay compilation (with SVG icon paths), `ms-scene` layout geometry & `CursorFollower`, and opt-in `stylePreset`/`textOverlays`/`cutFlash` support across `artistique`.
- **Project Details, Studio State Persistence & Live Preview Sync (`ms-films::atelier`, `ms-app::projet_pages`, `mde-stage`, `mde-render`, `mde-web/studio-pages`).** Atomic `StudioViewState` persistence in the atelier root (`studio-state.json`), `ProjectDetailsCard` & `LivePreviewSync` UI controller (`Proxy` / `Auto` / `Hd`), `previewFrameAt` / `syncLivePreview` TypeScript helpers, and loopback-only `StudioPagesClient`.
- **AI Edit Verification, Local Skill Discovery, MCP Tools & Resilient Updates (`ms-agents::verify`, `ms-maj::resilient`, `apps/mcp-server`).** Balanced JSON extraction, `verify_ai_edit_plan` guardrails (`<= 70%` cut ratio, silence snapping, overlap resolution, icon/effect checks, secret/email redaction) hooked into `service.rs`, offline `run_environment_self_check`, local `SKILL.md` video skill discovery, optional non-blocking `AuthProvider` / `ShareService` traits (`NoopAuthProvider` / `OfflineShareService` defaults), MCP tools `verify_ai_edit` and `detect_silences` (listed as `free` in `schemas/mcp-tools.txt`), and resilient update checks with `socle` compatibility and `.nouveau` SHA-256 staging integrity verification (`verify_staged_integrity`).
- **UV-Atlas API, MCP & MDSL Integration (`ms-api`, `apps/mcp-server`, `ms-mde-lang`, `ms-scene`).** Added `POST /api/uv-atlas` endpoint (full or `compact: true` output, HTTP 400 on invalid input), `uv_atlas` MCP tool (`free` in `schemas/mcp-tools.txt`, `FOR_A_FILM` light mode, compact token-safe metrics + optional `outputPath`), `autoUv` (`auto_uv`) setting on `object` in `schemas/mdsl-words.txt`, and `uv-atlas` reference documentation.
- **Scene Proof, Procedural World & Physics Wiring (`ms-api`, `apps/mcp-server`, `ms-mde-lang`, `ms-scene`).** Added optional `[scene3d]` MDSL blocks (`proof`, `procedural`, `physics`, `materialBsdf`, `hdrPost`), local API routes (`POST /api/scene-proof`, `GET /api/procedural/primitives`, `POST /api/physics/budget`), and `3D`-family MCP tools (`mde_verify_scene_proof`, `mde_list_procedural_primitives`, `mde_validate_physics_budget`, `free` in `schemas/mcp-tools.txt`, outside `FOR_A_FILM`).

## [0.7.7]

### Fixed
- **Light mode of the MCP server comes back by itself (`apps/mcp-server/src/families.ts`).** 0.7.6 kept every family opened by `more_tools` for ever, in `mcp-families.json`: once an AI had opened them all, every later film paid the 85 tools at each question. A family now stays open for 3 hours (across a restart of the server), then closes, keeping its own expiry timestamp rather than resetting earlier ones. The list without times written by 0.7.6 opens nothing. The test no longer writes in the person's data folder.
- **The window asks before an unknown tool of Motion Studio (`crates/ms-agents/src/permis.rs`).** `_ => Oui` is gone: each tool has its class in the new `schemas/mcp-tools.txt` (`free`, `note`, `ask`), and `apps/mcp-server/src/tools-list.test.ts` fails when a tool of the server is missing from it (it caught `analyze_fft`). `generate_voiceover`, `web_search`, `read_webpage` and `capture_webpage` are noted.
- **A release with a key is signed or not published (`.github/actions/preparer-release`, `scripts/signe-manifeste.mjs --cle-publique`).** When `crates/ms-maj/cle-publique.txt` holds a key, a missing `MDE_CLE_MISE_A_JOUR`, a missing/non-existent `--cle-publique` path, or a secret that is not its pair stops the release instead of publishing lists the programs would refuse.
- **Windows device names refused in update lists (`crates/ms-maj/src/manifeste.rs`).** `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, with or without extension, in any case.
- **Updates behind an antivirus or a school network (`crates/ms-maj/src/github.rs`).** The program now trusts the certificates of the system, like a browser; what it installs stays protected by the Ed25519 signature of the list and the SHA-256 of each file. `MDE_CERTIFICATS=<bundle.pem>` can replace the roots. The AI services client (`crates/ms-agents/src/service.rs`) gets the same roots.
- **When GitHub's API refuses**, the program reads the page `github.com/<repo>/releases/latest` (rejecting prereleases) and builds the addresses of the list, its signature and the pack from it: the limit of 60 API questions an hour no longer stops an update. No GitHub account is ever needed.
- **Failures said in words (`crates/ms-app/src/nouvelle.rs`).** Refused certificate (incl. Windows SChannel), no network, slow network, GitHub's limit with the time it lifts. An automatic check that fails logs a structured warning (`updates: check failed`, with `etape`, `genre`, `erreur`) and shows a quiet word in the status bar; the settings write the whole reason.
- **`analyze_fft` writes only a `.json` of data.** Its `out` goes through `refuseWhatIsNotWritten`: never `film.json`, `film.mdsl`, the promises, `film.old-*.json` or `.film.json.sha256`.
- **`refuseWhatIsNotWritten` matches `is_made`.** `project_write` refuses `film.old-*.json`, `*.film.old-*.json`, `.film.json.sha256` and `.*.film.json.sha256`, as the program does.
- **Plugins only over `https://` (`crates/ms-agents/src/catalogue.rs`).** In plain `http://` the catalogue, and the fingerprint the archive is checked against, could be changed on the way.
- **`ms-audio` is in the package.** Built by the pipeline, put in `outils/audio/`, found there by `apps/mcp-server/src/sound.ts`, and checked by `scripts/check-package.mjs`: `check_sound` and `analyze_fft` no longer depend on a `target/` folder that a package does not have.
- **`direction` refuses a setting no engine reads.** `images 30` is an `unknown-setting` error at its line, with the nearest setting (`fps`).
- **The length of a film is the length of its video.** `project_write` gave `seconds` as the sum of the scenes (61.6 s for a 60 s video); it now subtracts the dissolves as the render joins the scenes (`filmLengthSec` in `packages/artistique/src/son.ts`).

### Changed
- **The sounds of the starting atelier have one name, in English.** `sub-seismic-impact`, `heavy-metal-clang`, `hydraulic-piston`, `cinematic-whoosh`, `tension-riser`, `urban-wind-ambience`, `pulse-100`, `impulse-128`: folders and files renamed, `SOUND_ALIASES` and the sound entries of `alias_of` removed. A French name is an unknown sound.
- **`ms-colis` compiles nothing outside Windows.** Its dependencies moved under `[target.'cfg(windows)'.dependencies]`, as the crate is `#![cfg(windows)]`.

### Added
- **Resumed downloads, channels, mirror and rollback helpers (`crates/ms-maj`).** Retries cut range transfers from the first unfinished file (3 tries, skipping permanent errors), preserves `.reprise` across early failures with Windows `patiente` locking resilience, adds `Canal::Stable` / `Canal::Beta`, supports independent HTTPS mirrors (`source_url` / `MDE_UPDATE_URL`), and adds startup rollback helpers (`echange_avec_secours`, `valide_demarrage`, `restaure_si_echec`).
- Tests for what had none: `applique` (Windows) and `bascule` (Linux) exchange a ready `.nouveau` and keep the person's files, a missing or unfinished one leaves the program as it was; the states of the update screen (`nouvelle.rs`).
- `docs/plan-apres-0.7.7.md`: the order proposed for the large works.

## [0.7.6]

### Added
- **Pure-Rust audio engine (`crates/ms-audio`).** Zero-C pipeline (`symphonia`, `realfft`, `ebur128`, `rubato`, `hound`) with CLI `ms-audio` (`analyze`, `fft`, `master`), 4× oversampled brickwall true-peak limiter (`48 → 192 → 48 kHz`), exponential end fade-out, fast-path in `apps/mcp-server/src/sound.ts`, and new `analyze_fft` MCP tool (`64` log-spaced bands).
- **Native Rust 2D/typography engine (`crates/ms-2d`).** Zero-Chromium renderer using `vello_cpu 0.4`, `kurbo`, `peniko`, and `harfrust 0.15` (already in `Cargo.lock`) with embedded `instrument.ttf`/`mono.ttf`, `Text`/`Shape`/`Mask` layers, CLI `ms-2d` (raw RGBA → `ffmpeg` pipe or `.png`/`rien` benchmark), `ms-scene` `calques_2d` integration, WGSL `audio_fft(bin)` helper, and `text`/`shape`/`mask` in `schemas/mdsl-words.txt`.
- **IDE AI left sidebar (`crates/ms-app`).** Resizable left conversation sidebar (`320–560 px`, default `380 px`) docking the composer inside its bottom area on `Page::Creation`, reclaiming full height for the film and timeline. Includes `Chat` / `Sessions` header tabs with searchable session list, `tool_group_summary` revealed-only step counts (never `"Worked for N seconds"`), opaque SVG-style activity rail, live reasoning block timer (`184 px` max height), and differentiated code/diff/terminal expanders.
- **Dark-mode Background Layering & 4/8 px spacing tokens (`crates/ms-style`).** Monotonic elevation hierarchy (`page #141416 < panneau #1E1E22 < surface #25252B < eleve #2C2C34 < survol #32323B`), `filet_fort`, `discret`, `avert`, and `pub mod espace` (`U4`–`U24`, `MENU_PAD`, `MENU_GAP`, `POPUP_GAP`, `RAYON_*`) applied uniformly across `menus::cadre` and popovers.
- **Adaptive Smart Preview (`crates/ms-app/src/lecteur.rs`, `images.rs`, `ecran.rs`).** `ModeApercu` (`Auto` / `Proxy` / `HD`) and `QualiteApercu` switch playback/scrubbing to `<= 640 px` proxy frames and promote paused/settled frames to HD (`<= 1920 px`), with a live corner LOD badge.
- **Atelier UI redesign & remote plugin catalog (`crates/ms-agents/src/catalogue.rs`, `atelier.rs`, `outils.rs`).** Elevated card grid and structured 400 px inspector, plus remote `.tar.gz` plugin catalog support (`MDE_PLUGIN_CATALOGUE_URL`, cached in `catalogue.json`) with SHA-256 verification, traversal/symlink rejection, and MCP servers disabled by default.
- **3D Engine & MDSL (`crates/ms-scene`, `crates/ms-mde-lang`, `schemas/mdsl-words.txt`).**
  - `anchor` (`bottom`/`center`), `pivot`, `polygon` `plane xy` + `holes` ear-clipping bridging, custom `boite` bevel (`arrondi`), GLB glass material support, back-to-front glass sorting, dark-studio glass shading, HDR shoulder roll-off + strengthened swarm mass normalization, and frame telemetry (`avg_ms`, `p50_ms`, `p95_ms`, `p99_ms`, `max_ms` written to `<output>.metrics.json`).
  - `default object { grounded false }`, `shape ./path.wgsl` shorthand, `b`/`beat` time units (with `bpm`), and `soundbeds` `start`/`end`/`fadeIn`/`fadeOut`/`loop`.
  - English WGSL entry points and helpers (`fn shape`, `fn shade`/`fn light`, `TAU`, `hash3`) alongside legacy French symbols.
- **English standardization aliases (`packages/artistique`, `crates/ms-films`).** Canonical English React runtime props (`duration`, `beat`, `time`), 8 English sound ID aliases (`SOUND_ALIASES`), 26 English Atelier component aliases (`ATELIER_COMPONENT_ALIASES`), 22 prop aliases, and 7 gesture aliases — all backward-compatible with existing French names.
- **Session P95/P99 latency metrics (`crates/ms-metrics/src/session.rs`).** Bounded 512-sample ring buffer per API route reporting `p95` and `p99` in session summaries.

### Fixed
- **SSRF NAT64 IPv6 (`packages/mde-web/src/safe-fetch.ts`).** Recognizes `64:ff9b::/96` and `64:ff9c::/96` by validating the embedded IPv4 address (unblocking public CDNs such as `cdn.freesound.org` while keeping loopback/private/link-local blocked).
- **FFmpeg render pipeline (`scripts/render-artistique.mjs`, `scripts/audit-mp4.mjs`).** Re-pins `settb=1/${fps}` after every `concat` before `xfade`, uses `-c copy` concat demuxer for all-cut batches, pins `batch-*`/`vbatch-*` in LRU cache, adds `alimiter=limit=0.841` (~`-1.5 dBTP`) and global `afade=t=out` (default `0.3 s`), aligns `overlapOutFrames` and `soundbedTimings`, keeps all 12 frames in `around` preview strips, and adds `blackdetect` + `AUDIO_TRUE_PEAK_HIGH` warnings in `audit-mp4.mjs`.
- **`check_sound` (`apps/mcp-server/src/sound.ts`, `workspace-tools.ts`).** Removes the 16-hit truncation cap (512 cap), detects hits at `t = 0.0 s`, aligns true-peak warning to `> -1.0 dBTP`, and reads per-scene `cues` with `xfadeStarts`.
- **MCP reliability & token reduction (`apps/mcp-server`).** Deduplicates shared transitive `needs` in `atelier_use`, adds batch mode + compact response to `atelier_feedback`, compacts `sound_find`, adds `include_files` (default `false`) to `project_get`, caps `wait_sec` at `150 s` with compact `project_render_status`, and adds `safeTruncateMarkdown` in `skills-loader.ts` so `VISION.md` is never cut mid-tag.
- **Validators & aspect ratios (`packages/shared-schemas`, `compiler.ts`, `validate.ts`, `validate.rs`).** Supports arbitrary even `W:H` formats (`7:8` -> `944×1080`, `4:5` -> `864×1080`), aligns `MdeProjectSchema` with `mde/v6` silent/`cut` films, and prevents `LONG_SCENE_MISSING_CUES` / `VISUAL_MONOTONY` false positives on rich `scene-3d`/`scene-hdr`/`layers` scenes.
- **Canvas2D Atelier scripts (`gestes.ts`, `dessin.ts`, `nuee-en-mot.tsx`).** `composer()` saves/restores canvas font state and adds `cx`; `flou()` accepts optional `[min, max]` cut bounds; `melange()` parses `#hex` and `rgb()`/`rgba()` without `NaN`; `useToile()` guards null ref and resets canvas state.
- **3D engine pivots & warnings (`crates/ms-scene`).** Objects with `grounded false` or `anchor center` rotate/scale around their center; invisible pivot objects (`lot == None`) no longer emit false frustum warnings.
- **Backend API performance & legacy 404 (`crates/ms-films`, `crates/ms-api`).** Caches `Atelier::mind()` with mutation invalidation, eliminates duplicate `get()`/`entry()` scans, moves `/api/langage/compile` into `spawn_blocking` without redundant JSON round-trips, adds `?include_files=false` on `GET /api/films/{id}`, and falls back to modern `film_renders` on `GET /api/videos/{id}/compare`.

## [0.7.5]

### Added
- **Updates from the window (`crates/ms-maj`).** The program checks GitHub for the latest release automatically every 10 minutes while open (off in Réglages > Mises à jour or with `MDE_SANS_MISE_A_JOUR=1`), shows a banner with the notes and size to download, fetches only changed files from a per-file compressed pack (HTTP Range), verifies each file against a list signed with the owner's Ed25519 key, prepares the new version in `.nouveau`, displays a dedicated waiting screen during download and restart (with background option), and exchanges the folders at restart. Windows: the new `Desinstaller.exe --appliquer --dossier X --relancer` does the exchange once Motion Studio closes. Linux: the window exchanges, a shell restarts it. Unsigned, foreign-signed, older or other-system lists are never installed. See `docs/architecture/mise-a-jour.md`.
- **Release lists and packs.** `pipeline.yml` makes `MotionStudio-<os>.json` and `.pack` with the new `manifeste` program; `preparer-release` writes the version and signs them (`scripts/signe-manifeste.mjs`, secret `MDE_CLE_MISE_A_JOUR`); `release.yml` publishes them when signed. `scripts/cle-mise-a-jour.mjs` makes the key, once, on the owner's computer.

### Changed
- **`place.rs` moved from `ms-colis` to `ms-maj`.** The installer and the update share the same exchange of folders; its tests with real parcels stay in `crates/ms-colis/src/place_tests.rs`.
- **A window that explains itself (`feat/interface-claire`).** People found the window confusing; it now borrows the layout of the tools they already know.
  - **A named side bar**, as in VS Code or DaVinci Resolve: the name of the program, then three groups (Create, Library, Artificial intelligence), each place with its word and its shortcut. Ctrl B folds it to its drawings, and the choice is kept.
  - **A status bar** at the very bottom, as in a code editor: the AI that answers (or a click to choose one), the video being made, update status, and the version.
  - **Ctrl P finds anything**: pages, open films and actions, typed without accents and in any order.
  - **"Getting started" on an empty home page**, as on the first screen of a video editor: choose your AI, describe your film, watch then make the video, and three ways in (an idea, a video of me, a video I like). With films but no AI, the first step stays at the top.
  - **Watch and Editing are two modes in the header of a film**, as the workspaces of a video editor, always in view.

### Removed
- The question "Switch to editing?" that came up over the film, and the "Editing" button of the request bar: the mode switch in the header replaces both.

## [0.7.4]

### Changed
- **Sound tool permissions (`crates/ms-agents/src/permis.rs`).** `sound_make` now asks for confirmation (`Demande`) because it spends the user's ElevenLabs credits; `sound_keep` and `sound_find` are noted (`Note`) like `download_media`.
- **English-only sound genres (no French aliases).** `GENRES` in `packages/artistique/src/son.ts`, `schemas/mdsl-words.txt` (`[direction]` / `[values genre]`), and the skill references (`son-genres.md`, `son-design.md`, `son.md`) now use: `tutorial`, `product`, `ad`, `social`, `documentary`, `story`, `music-video`, `data`, `lesson`, `trailer`, `event`, `ambient`.
- **Compiler validation for `direction.genre`.** `ms-mde-lang` rejects unknown or French genre names at their source line and lists the valid English genres in its suggestion.

### Fixed
- **`filmSound` compiles `film.mdsl` first.** `apps/mcp-server/src/film-sound.ts` calls `compileFilm(root)` before reading the compiled file, returns its errors verbatim, and returns `missing(root)` instead of throwing `ENOENT` when `film.mdsl` is absent. `check_film_sound` now documents `film.mdsl`.
- **Program-generated file guards (`crates/ms-films/src/source.rs`).** `is_made` now also matches `film.old-*.json`, `*.film.old-*.json`, `.film.json.sha256`, and `.*.film.json.sha256`.
- **`artistique-sdk` skill.** Removed the obsolete JSON `ArtistiqueVideoSpec` contract and directed film authoring to `film.mdsl` via the `mde` skill.

## [0.7.3]

### Added
- **Fast, cue-aware preview & 3D telemetry.** `project_preview` defaults to `quality: "fast"` (`draft` profile), samples `--preview-multi` merged with scene `cue` times (or `at_pct`), cleans stale PNGs in `tmp/apercu/`, and returns 3D frustum-clipping, blown-out white, and DOM text-collision `warnings`.
- **Longer waits, self-documenting tools & offline GeoJSON.** `wait_sec` max raised from 50 s to 300 s on `project_render_status` and `project_export`. `more_tools` returns parameter schemas for unlocked tools. New `project_geo` tool projects GeoJSON / Overpass coordinates to local metres with simplification and WGSL output.
- **3D `scene-hdr` & WGSL upgrades.** Non-uniform keyframe scale (`size [x, y, z]`), `polygon` concave 2D extrusion (`contour`, ear clipping), `params` (16 floats) and `data` storage buffer for WGSL `swarm` shaders, `// @include "./file.wgsl"` support, damped camera `shake`, `speed` / `timeMap` time-remapping, `spring` and `bezier(...)` easing, and parentable `light` (`follow`), all registered in `schemas/mdsl-words.txt` (English-only `film.mdsl`).
- **3D-to-2D bridge.** Sibling `.tsx` layers inside a `scene-3d` / `scene-hdr` scene receive `project([x, y, z])` and `anchors`, scoped per `<Scene>` so 2D scenes never inherit stale 3D state.
- **Sound 0.7.3.** Whole-film loudness mastering (`direction.loudness`, default −16 LUFS, peak −1 dBTP), simultaneous `audioTrack`/`soundtrack` + `music` + `soundbeds` + `cue`, per-cue `volume` (`dB` or linear) and `pitch`, atelier/file resolution on `cue`, removal of automatic transition whooshes, spectral sub-bass/transient/sync analysis in `check_sound`, and 7 new CC0 sounds in the starting atelier (`impact-sub-sismique`, `choc-metal-lourd`, `verin-hydraulique`, `whoosh-cinematique`, `montee-tension`, `ambiance-ville-vent`, `pulsation-100`).

- **Sounds from everywhere, the atelier as a memory.** `sound_find` searches the atelier and the free catalogues (Openverse, Wikimedia Commons; CC0 and CC BY only) at every call, Openverse at most 20 times a minute and 200 a day. `sound_keep` downloads, converts to 48 kHz WAV, measures the loudness and the second of the hit, writes the licence card, saves it in the atelier and gives the `cue` line. `sound_make` makes a missing effect with ElevenLabs (`ELEVENLABS_API_KEY`).
- **Sounds on a word or a beat.** `cue $voice.word#2 <sound>` plays on a word of the transcript, `cue $beat.8 <sound>` on a beat of the music.
- **Twelve kinds of film.** `direction { genre tuto }` (tuto, produit, pub, reseau, documentaire, histoire, clip, donnees, cours, trailer, evenement, ambiance) sets the loudness, how many strong sounds fit in 30 s and how far the music stays under the voice. Skill page `son-genres.md`.
- **Sound check before the render.** `check_film_sound`, and a `sound` list in `project_preview`: a sound that hits too close to a cut, too many strong sounds, music over the voice, an atelier id that does not exist.
- **Credits written by the render.** A CC BY or generated sound gives `<film>.credits.txt` and a `comment` line in the MP4.
### Fixed
- `project_get` excludes `tmp` and `partage` from the file listing.
- `atelier_feedback` tracks copied sounds (`impulsion-128`) and skips items already rated for the same project.
- Automatic atelier suggestions exclude `finition` on `scene-3d` / `scene-hdr` films and down-rank ungeneralized single-project `candidat` items.
- The desktop assistant prompt clarifies that `.tsx`, `.wgsl`, and `donnees/*.json` are allowed alongside `film.mdsl`.
- Per-scene Tailwind CSS compilation keeps unchanged scenes cached when a sibling scene changes.
- Atelier accepts `.mdsl` and `.wgsl` files for reusable 3D bricks.
- In a film cut in groups of scenes, a `cue` now plays at the real start of its scene, after the dissolves, and a `cue` written in the film is no longer lost.
- No sound is added to each scene in the master-audio path either: only `cue` and `transition { sfx }` play.

## [0.7.2]

### Changed
- **`film.mdsl` is written in English only.** The words of the language were already English; now the settings and their values are too: `ground studio`, `material lacquer`, `ease launch`, `place bottom-left`, `from 1s`, `layer background { color #000 }`, `asset vase model ./vase.glb`. A French name (`matiere`, `fond`, `bas-gauche`, `de`…) is an error that gives the English word to write. `film.json` keeps the names of the engines: it is internal. The words are listed once, in `schemas/mdsl-words.txt`, read by the compiler and by what writes `film.mdsl` for you (`atelier_use`, a new film around a video).
- **The settings are checked before the render.** In `scene-3d`, `scene-hdr`, `background`, `image` and `video`, an unknown setting or value is refused at its line, with the list of the right ones.
- **The error codes are English**: `duplicate`, `unknown-name`, `unknown-prop`, `promise-broken`… (`mde-lang explain <code>`). The messages still follow `--lang`.
- The checks of the render (Artistique) speak French by default and English with `--lang en`, like the rest of the language. Their advice is written in `film.mdsl`, not in JSON.
- The page of the settings is `mde/settings` (it was `mde/film-json`), in English, with the settings of a layer and of the built-in layers.
- `study_video` says how to read its `style.json` in `film.mdsl` (`data style ./donnees/style.json`, then `$data.style.colors.accent`). Its names are English: `colors`, `rhythm`, `texts`.

### Fixed
- A `film.json` written by someone is never written over: each one is kept beside the film under its own name, `film.old-<date>.json`. The program knows its own file by its content.
- Two examples of the method were refused by the compiler (`framing`, `place`). Every `mdsl` block of the skills is now compiled by a test.

### Removed
- The resource `motion://schema/v6`, which served a JSON schema to AIs. The schema stays with the engine.

## [0.7.0]

### Changed
- **`film.mdsl` is the only format of a film.** You, the AI and the window write in it; `film.json` is an internal file the program makes for its engines.
- The window shows, edits and undoes `film.mdsl`: what is wrong is said at its line.
- `atelier_use` returns a scene in the MDE language, accepted as it is, and a new project starts with its `film.mdsl`.
- The AI of the window asks before it touches `film.promises.mdsl`, and can never write `film.json`.
- `examples/caret` holds one film written both ways, in the MDE language and in JSON, and says why JSON was left. The JSON is only there to be compared.
- `mde-lang` is delivered with the program: it needs nothing else to read a film.

### Removed
- **JSON is no longer accepted**, neither as `film.json` nor inside a `.mdsl`: the error says what to write. **A film made with 0.6.0 or before that has only a `film.json` no longer opens in 0.7.0.** Before updating, turn it into text with `mde-lang decompile film.json -o film.mdsl`, built from the repository at the tag `v0.6.0` (`cargo build --release -p ms-mde-lang`).
- The commands that read or migrated old films: `mde-lang decompile` and `mesure`, `mde-migrate.mjs`, `merge-chapters.mjs`, `mde8.mjs migrate` and `check --legacy`.
- Nine MCP tools that edited or migrated JSON: `patch_mde_scene`, `patch_mde_element`, `update_mde_timeline`, `apply_patch`, `rollback_mde_revision`, `refine_mde_scene`, `autofix_mde`, `upsert_chapter`, `migrate_mde_v5_to_v6`. `project_write` with `edits` does this work on the text.

## [0.6.0]

### Added
- **The MDE language.** A film can be written in `film.mdsl`, a short text that becomes `film.json`: named values, templates, loops, conditions, units, calculations, code inside. On a one-minute film written with it, 85% fewer characters than the JSON. `film.json` still works as before.
- **Errors that say where and what to write**: the line, the column, the correction, all at once. In French or in English.
- **Your promises are kept.** `film.promises.mdsl` holds what you ask of a film (format, length, captions…). It is checked each time, and the AI can never change it.
- **`mde-lang`**, a command built from the repository, to check a film, translate an existing `film.json`, and explain an error.
- **Colours in VS Code** for `.mdsl` files (`editors/vscode-mdsl`).

### Changed
- An AI that calls the project `id`, `project` or `project_id` is understood by every tool.
- A film written in `film.mdsl` and changed by hand in the window keeps that change: the AI is told what you changed, and carries it over before it goes on.
- What the render would refuse is said at the line of `film.mdsl` that wrote it.

### Fixed
- The default value of a prop described with `extern` reaches the component.
- `mde-lang check --json` answers on the standard output.

## [0.5.1]

### Added
- **Several films at once.** Each film keeps its conversation, its AI at work and its place while you look at another. Conversations are there again after a restart.
- **Three levels of permission.** The usual work asks nothing, an install is noted, what deletes or leaves the project asks. You can sign out of an AI's account.
- **Inspiration**: import a video you like, an AI looks at it and writes skills that go to the atelier.
- **`study_picture`**: takes a still picture apart without drawing it again. Subject cut out, silhouette, outline, mesh, skeleton with its angles, dominant colours, empty places for a panel. Its method: `mde/image-etudiee`.
- **Exports**: a looping GIF, an MP4 as it is or under a size, the whole project as a zip. Progress, stop and errors, from the window and from the AI (`project_export`).
- **The AI looks at its work**: after a change, it receives pictures of each scene and judges them before it delivers. Also with a key.
- **The bar takes files and dictation.** Drop a picture, choose the effort in one click, speak instead of typing. Dictation works on the computer, once its listening program is downloaded.
- **Your own address**: any service that speaks like OpenAI is added, tried and used from Models. Tokens, time and cost by AI, by model and by project.
- **The keyboard does everything**: undo, redo, search, pages, zoom, full screen, and a menu under the right click. `F1` lists the keys.
- **A monospace typeface** for films (`MONO`, JetBrains Mono).

### Changed
- **The former portal is gone.** Voices, layouts and the network of the atelier are pages of the window.
- The picture of the film zooms, moves, goes full screen and shows what stays readable once published. The editing does not change.
- The AI goes through the tools of Motion Studio first. A command that would go round them is stopped with the name of the right tool, and noted.

### Fixed
- Moving in a finished video shows its picture at once.
- A film whose drawing alone had changed was neither checked nor looked at, and its old video was shown as if it were up to date.
- DeepSeek models that think stopped at the second question.
- A microphone that gives nothing could have kept the dictation waiting for ever.
- Connecting Claude Code, or another AI program, could fail the first time on a slow disk. The server they start is now one file instead of 360, and the big libraries are read only when they serve.

## [0.5.0]

### Added: Motion Studio has its own window
- **A native application, in Rust.** The window is drawn by the graphics card, without a browser. Closing it leaves the program near the clock, and the renders go on. Launching the program again brings the window forward.
- **Films as glass folders**, a bar at the bottom to say what you want, and an editing mode with a timeline, the settings of each scene and its code.
- **Conversation with the AI**: what it reads, writes and hands over is seen step by step. Twenty-nine to choose from, with an account, with a key or on the PC, and the tokens they announce. Claude works with a key; a Claude subscription is used from Claude Code, connected from the Settings.
- **The exact model**: the list comes from the AI itself, and the one you choose is the one that answers.
- **Tools of the AI**: add skills, MCP servers and plugins, try them, switch them on or off. An AI on the PC or with a key can use them as well as one with an account.
- **Automatic steps**: the engine checks the film after each change and the AI corrects what it refuses. On request, it repairs a failed video and reads its work again.
- **Fewer questions**: looking things up with the tools of Motion Studio asks nothing. What changes something is asked, once for the whole conversation if you wish.
- **Fewer tokens**: what the atelier holds is proposed before writing, tools are described when they serve, and an old reading leaves the conversation.
- **Making and watching the video**: quality, progress, the picture being drawn, then the video with its sound. Point at the picture to say what is wrong; the AI receives it.
- **Edit a video of me**: choose or drop a video where someone speaks. The silences go, the real voice stays, and the drawings come around the person.
- **Atelier**: each thing is shown as what it is. A component by its picture, a sound by its wave, a style by its colours, a model of film by its acts.
- **French and English** everywhere, light and dark, with or without movement.

### Added: installing
- **One file to launch on Windows**: it installs, recognises the version in place, updates and uninstalls.
- **One journal per session**, named by its dates. Measurements, nothing personal.

### Fixed
- A film made from your own video could be refused by the engine. When a video fails, the window now says why and offers to give it to the AI.
- On Linux without a graphics card, parts of a 3D scene could stay black.

### Changed
- The documentation and the skills are in English. `README.fr.md` stays in French, and the AI answers in the language of the person.
- The former portal stays for the voices, the layouts and the network of the atelier. It opens from the Settings or from the icon near the clock.

## [0.1.0 to 0.4.0]

### Added: the 3D engine draws more than places
- **Points, strokes and veils of light**, up to hundreds of thousands, that change shape: `scene-hdr` and `nuees` in `film.json`.
- **Metal, glass and lamp reflections**, glow, motion blur, fine edges, and your own WGSL function for a shape.
- **The MCP sound tool** and atelier search by technique.
- **Very short shots**: a shot without voice under 1.5 s gives a warning, no longer a refusal, and keeps its exact duration.
- **"Le point sur les i"**, a one-minute video at the top of the README, which shows what MDE can do.

### Fixed: videos inside a scene
- The final render stopped because it could not read the frames of the video.
- The first frame was white.
- One frame out of three was shown twice, and the next one skipped.
- The MCP refused to write a `.wgsl` file.

### Added
- **Portal** rebuilt and included in the executable: Home, Films, Renders, Voices, Library, AI connection, Settings, in light and dark.
- **Workspace**: one project = one folder, chosen in the Settings or with the MCP tool `workspace`. Temporary files go in the system's data folder.
- **Render queue** that persists, shared by the portal and the MCP: pause, stop, resume after a restart.
- **Package to download** for Windows and Linux, tried by GitHub Actions.
- **A single pipeline**, from the checks to the tried package, and a separate **release**, automatic or manual, whose version comes from the commits.
- **Licence notices** for the program's libraries and fonts, written into the package and checked.

### Added: 3D and know-how
- **Our own 3D engine**, in Rust: `scene-3d` in `film.json` gives a place, a time of day, a camera and objects. From 387 to 40 ms per frame on the desert, from 109 to 35 ms on the temple, on a small PC.
- **`mde` skill**: seven new pages (animation, drawing, sound, volume, recipes, defects, 3D scene), and the story, direction and critique pages completed.
- **"How it works" guide** redone: getting started, who does what, the skills, 3D, common questions.
- **Example** `examples/le-chemin-de-l-eau`: a short 3D film, to open and copy.

### Changed
- The fade between two scenes is smooth, without grain. An old film rendered again will have these fades.

### Added: the atelier
- **Atelier**: a linked memory, shared by all the films. Components, sounds, styles, lessons and templates are kept there with their instructions, their links, their versions and their history. What is used stays in front, the rest fades without being deleted.
- **Six MCP tools** (`atelier_*`) and thirteen first items supplied.
- **Scenes in React**: `customHtmlRef` accepts a `.tsx` file.
- **Atelier page** of the portal: the network, the entries, the search.

### Fixed
- The progress bar at the bottom of the picture was shown without being asked for. It is hidden, except with `hideFooter: false`.
- An address such as `localhost.evil.com` passed the API's origin check.
- A failed drawing gave a coloured card without warning; it is now an error.

### Removed
- `apps/dashboard`, replaced by the portal.

## [0.1.0] - 2026-12-25

### Added
- **Rust Windows runtime (`MotionStudio.exe`)**: light daemon with no console in release, Windows System Tray, local Axum API (`127.0.0.1:4789`), real-time WebSocket, `Origin` anti-CSRF guard, `x-request-id` and structured JSON errors.
- **SQLite persistence (SQLx + WAL)**: Workspaces, Projects, BrandKits, Assets, Videos, Scenes, immutable Versions, Jobs, immutable Renders, SharedComponents, ComponentAdapters and OptimizationRecommendations.
- **Hybrid Video Engine**: `ms-worker-host` (cache by SHA-256 hash of the scene, FFmpeg `-c copy` concatenation, clean cancellation) + `packages/video-engine` (BrandKit, GSAP bridge) + `packages/scene-library` (4 templates).
- **Component Intelligence**: `ms-analyzer` (external scan, SHA-256 fingerprint, CSS/Tailwind token extraction, multi-criteria scoring 0–100) + `packages/component-registry`.
- **MCP Server & 12 AI Skills**: `apps/mcp-server` (17 compact tools validated with Zod, pagination, Resources, Prompts) and 12 progressive Skills in `skills/`.
- **Advanced Observability**: ring buffer of Windows metrics, render comparator V(n-1) vs V(n), automatic detection of regressions and recommendations with figures.
- **Web Dashboard (Blue / Green / Black)**: React 19 + Vite 8 + Tailwind v4 interface polished with `impeccable` (Studio & Projects, Components, Monitoring, AI Agents & MCP).
- **DevOps & CI/CD**: `start-dev.ps1`, GitHub Actions CI (`verify_rust`, `verify_dashboard`, `verify_mcp`, `smoke_runtime_windows`), `Docs Drift Check` and `Release Windows`.
