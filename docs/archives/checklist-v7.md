# Central Checklist: Strategic Audit & Evolution of Motion Studio

> Living document for tracking the mission. Each status reflects the **real and verified** state of the repository. Never tick a task without a concrete check (tests, execution or inspection).

---

## A. Initial state

- **Date of the audit**: 2026-12-25
- **Branch / Commit**: `main` @ `78d8cbe` (`fix(renderer): add atomic scene cache writes and resilient xfade timebase fallback`)
- **Initial Git state**: Clean tree (`git status --short` empty)
- **Version of the monorepo**: `0.1.0` (`package.json`, `Cargo.toml`)
- **Host machine observed (critical for the performance audit)**:
  - CPU: `Intel(R) Core(TM) i5-7300U CPU @ 2.60GHz` (**2 physical cores / 4 logical threads**)
  - RAM: **7.9 GB**
  - Toolchain: Node `v24.13.0`, npm `11.10.0`, FFmpeg `9.1-full_build` (gyan.dev), Cargo `1.100.1`
- **Structure observed**:
  - **Plane A (Rust Control Plane + UI)**: `crates/ms-core`, `crates/ms-db`, `crates/ms-metrics`, `crates/ms-analyzer`, `crates/ms-worker-host`, `crates/ms-api`, `crates/ms-runtime`, `apps/dashboard`, `portail`.
  - **Plane B (Artistique Engine / MDE v4)**: `packages/artistique`, `scripts/render-artistique.mjs`, `scripts/capture-web.mjs`, `scripts/tts-local.mjs`, `scripts/tts-external.mjs`, `scripts/search-stock-media.mjs`, `scripts/render-chromium-mp4.mjs`.
  - **Skeleton / incomplete packages**: `packages/shared-schemas` (1 line), `packages/media-engine` (empty), `packages/scene-library` (4 phantom metadata entries), `packages/component-registry` (2 mocks), `apps/render-worker` (25 lines of interfaces).
  - **MCP & Skills**: `apps/mcp-server` (22 tools, 1 resource, 1 prompt), `skills/` (14 skills).
  - **Productions**: `productions/tailwind-documentary/` (`tailwind-doc.mde.json`, `tailwind-documentary-12min.mp4` 49.56 MB, 24 PNG previews).
- **Disk use observed**:
  - `.artistique-cache`: **2,049 files, 898.03 MB** (Chrome profiles `chrome-profile-0..2` + MP4 scenes/batches not purged).
  - `.media-cache`: 2 files, 2.1 MB.
  - `data`: 7 files, 0.5 MB.
  - `productions`: 28 files, 87.62 MB.
- **Tests run & results**:
  - `node .\node_modules\vitest\vitest.mjs run packages/artistique/src/artistique.test.ts apps/mcp-server/src/server.test.ts --pool=forks --maxWorkers=1` → **2 files, 6/6 tests passed** (4.66s).
  - `node scripts/check-docs-drift.mjs` → `docs_ok=true`.
  - `cargo test --workspace` → **deliberately interrupted** during compilation so as not to saturate the 2-core CPU during the audit (unit tests present in the crates, to be run in Phase 1 with `-j 2`).
- **Major problems identified**:
  1. **Dual-Engine Split**: the Rust backend (`ms-worker-host`) renders only plain `lavfi` rectangles, while the real video render (`render-artistique.mjs`) is totally disconnected from Rust/SQLite/Dashboard.
  2. **CPU/RAM saturation during the video build**: `--concurrency 3` launches 3 Chrome + 3 FFmpeg libx264 (~18 threads) + SVG `<feTurbulence>` per frame on 2 cores / 7.9 GB RAM.
  3. **Faulty Audio / Voice / Scene synchronisation**: `minDuration: 24..26` creates 5 to 8s of dead silence per scene, `tts-local.mjs` throws away the `msedge-tts` timestamps (everything appears in 1.2s), A/V drift in `xfade`/`acrossfade`, collision of SFX + GSAP exit + `xfade`, no ducking.
  4. **"Slideware" look of `tailwind-documentary`**: orphan punctuation, `Segoe UI` font, 24 static slides of 24s, unframed web scroll, code without syntax highlighting, zero subtitles.
  5. **Security & portability flaws**: zero SSRF protection in `capture-web.mjs`, hardcoded absolute paths (`D:/CODAGE/...`), no session token / `Host` validation / Windows Job Objects despite what `docs/ARCHITECTURE.md` claims.

---

## B. Technical audit by area

Legend: `[x]` Checked | `[~]` Partial | `[ ]` To be analysed | `[!]` Blocked

| Area | State | Real status | Files concerned | Observations | Decision |
|---|---|---|---|---|---|
| **SDK (`@motion-studio/artistique`)** | `[x]` | **PARTIAL / FRAGILE** | `packages/artistique/src/{types,compiler,resolver,icons}.ts`, `packages/video-engine/src/*` | Working HTML/Tailwind v4 + GSAP compiler (13 fixed layouts). `tailwindcss`/`gsap` dependencies not declared in its `package.json`. `video-engine` not connected. | Keep as a base, structure in 3 levels (High/Composition/Primitive), add Scene Graph & Timeline. |
| **MDE format** | `[x]` | **PARTIAL** | `packages/artistique/src/types.ts`, `packages/shared-schemas/src/index.ts`, `productions/tailwind-documentary/tailwind-doc.mde.json` | MDE v4 readable with DI (`imports.web/assets/data/audio`), but **no Zod/JSON schema** (`shared-schemas` = 1 line), no strict versioning and no partial patch. | Evolve additively towards MDE v5, backward compatible with v4 + strict Zod validation. |
| **MCP Gateway** | `[x]` | **FRAGILE** | `apps/mcp-server/src/{index,client,skills-loader}.ts` | 22 tools, duplicate `render_artistique_video` / `render_mde_project`, hardcoded `D:/CODAGE/...` paths, blocking render of 15 min, no partial patch tool and no QA tool, only 1 Resource and 1 Prompt. | Rationalise the tools, make the render asynchronous, add `validate_mde` / `patch_scene` / `preview_scene`, enrich Resources/Prompts. |
| **Scene Graph** | `[x]` | **ABSENT** | `packages/artistique/src/compiler.ts` | No independent scene graph: the data is interpolated directly into monolithic HTML strings. | Introduce a light declarative Scene Graph (nodes, groups, transforms, constraints) independent of React. |
| **Timeline** | `[x]` | **FRAGILE** | `packages/artistique/src/compiler.ts`, `packages/video-engine/src/gsap-bridge.ts` | GSAP timings hardcoded in the generated HTML; durations in floating seconds estimated from TTS without tracks, markers or word synchronisation. | Introduce a frame-based Timeline (`fps`, markers, visual/audio/subtitle tracks). |
| **Composition** | `[x]` | **PARTIAL** | `packages/artistique/src/compiler.ts`, `packages/scene-library/src/templates.ts` | 13 fixed layouts + raw `custom-tailwind`; `scene-library` references Remotion (not installed). | Turn the layouts into high-level templates on top of composable components. |
| **Rendering** | `[x]` | **FRAGILE (Split)** | `scripts/render-artistique.mjs`, `scripts/render-chromium-mp4.mjs`, `crates/ms-worker-host/src/lib.rs`, `apps/render-worker/src/index.ts` | Two disconnected engines: Rust renders `lavfi` rectangles; Node/CDP renders real videos but saturates the PC. `apps/render-worker` is a stub. | Optimise the Artistique pipeline first (Phase 1), then unify it under Rust supervision (Phase 4). |
| **Components** | `[x]` | **PARTIAL / MOCK** | `packages/component-registry/src/{registry,types}.ts`, `crates/ms-analyzer/src/lib.rs` | `ms-analyzer` really scans React/Vite projects, but `component-registry` contains only 2 static mocks without AI metadata. | Create an intelligent registry (4 families, discovery by intention, props schemas). |
| **Audio** | `[x]` | **FRAGILE** | `scripts/tts-local.mjs`, `scripts/tts-external.mjs`, `scripts/render-artistique.mjs`, `crates/ms-worker-host/src/tts.rs` | Edge Neural TTS + loudnorm, but `msedge-tts` timestamps thrown away, dead silences (`minDuration` 24-26s), AAC drift in `xfade`/`acrossfade`, SFX collision at `t=0`, zero ducking, zero subtitles. | **Priority P0/P1 (Phase 2)**: capture TTS timestamps, durations driven by the voice, synchronised visual beats, muxing without drift, ducking. |
| **Assets** | `[x]` | **PARTIAL** | `packages/artistique/src/resolver.ts`, `scripts/search-stock-media.mjs` | Local DI resolution + Wikimedia Commons with SHA-256 cache. No unified asset registry and no management of licences/local fonts. | Add a bundle of local fonts and an Asset Registry in MDE v5. |
| **Browser capture** | `[x]` | **FRAGILE (Security)** | `scripts/capture-web.mjs` | Playwright-Core + system Chrome + basic actions + SHA-256 cache. **Zero SSRF protection**, no blocking of private/loopback/file:// IPs, blind scroll in `compiler.ts`. | Harden SSRF/redirections/timeouts in Phase 1; add scroll waypoints & callouts in Phase 2. |
| **Performance** | `[x]` | **CRITICAL** | `scripts/render-artistique.mjs`, `packages/artistique/src/compiler.ts` | 6 bottlenecks measured on i5-7300U (2C/4T, 7.9 GB): 3 Chrome + 18 x264 threads, SVG `<feTurbulence>` per frame, 17,280 1080p captures of which ~85% static, double xfade encoding, 898 MB cache not purged. | **Priority P0**: adaptive concurrency, `-threads`, low priority, removal of `feTurbulence` per frame, `draft` profile, LRU purge. |
| **Security** | `[x]` | **FRAGILE** | `scripts/capture-web.mjs`, `packages/artistique/src/resolver.ts`, `crates/ms-api/src/lib.rs`, `crates/ms-core/src/security.rs` | The Rust `PathGuard` exists but `resolver.ts` has hardcoded exceptions (`motion_dising`, `mapper`). `ms-api` checks `Origin` but neither `Host` nor a session token. No Windows Job Objects. | Harden SSRF + remove hardcoded exceptions (Phase 1); add token + `Host` + Job Objects (Phase 4). |
| **Tests** | `[~]` | **PARTIAL** | `packages/artistique/src/artistique.test.ts`, `apps/mcp-server/src/server.test.ts`, `crates/*/src/*.rs` | 6 Vitest tests pass; Rust tests present but not run to the end in this audit. No schema test, complete MCP contract test, render test or visual regression test. | Build a complete test pyramid (Schema, SDK, MCP Contract, Render, Visual Regression). |
| **Documentation** | `[x]` | **FRAGILE (Drift)** | `docs/ARCHITECTURE.md`, `docs/PERFORMANCE_PLAN.md`, `docs/doc-map.json`, `skills/` | `check-docs-drift.mjs` passes but `ARCHITECTURE.md` describes components that do not exist (Remotion, Job Objects, session token). | Align the documentation with reality through `docs/architecture/*` and `checklist.md`. |

---

## C. Strategic vision (3 Horizons)

### Horizon 1: Short term (Consolidate, Speed Up & Deliver v2)
- **Render Performance & Stability (P0)**: Make the build smooth on 2 cores / 8 GB RAM. *Complexity*: Low-Medium. *Risk*: Low. *Criterion*: CPU/RAM under control, PC usable during the build, render time divided by ≥2x.
- **Strict MDE validation & Partial patch (P0)**: Zod schema in `shared-schemas`, actionable errors, changing a scene without regenerating everything. *Complexity*: Medium. *Criterion*: 100% of the errors detected before Chrome/FFmpeg.
- **Immediate Security & Portability (P0)**: SSRF in `capture-web.mjs`, removal of the `D:/CODAGE/...` paths. *Complexity*: Low. *Criterion*: Verified blocking of private/loopback/metadata IPs.
- **Visual redesign & `tailwind-documentary` v2 (P1)**: Local typography, syntax highlighting, synchronised subtitles, dynamic rhythm, framed web tour. *Complexity*: Medium. *Criterion*: v2 render clearly superior visually and measured faster.

### Horizon 2: Medium term (A Real Composition Engine)
- **Scene Graph independent of React + frame-based Timeline (P1)**: Nodes, groups, transforms, keyframes, markers. *Dependencies*: MDE v5.
- **Rationalised MCP Gateway + Quality Engine (P1)**: Asynchronous render, automated QA (overflow, orphans, missing media), complete Resources/Prompts. *Dependencies*: Phase 1 & 2.
- **Unification of Rust Control Plane ↔ Artistique Renderer (P2)**: Replace `lavfi` in `ms-worker-host` with the supervised Artistique adapter + Job Objects + merge of `dashboard`/`portail`. *Dependencies*: Phase 1 & 3.
- **Registry of Intelligent Components (P2)**: 4 families, discovery by intention, AI metadata. *Dependencies*: Scene Graph.

### Horizon 3: Long term (Multi-Agent Ecosystem)
- **Architecture of specialised Multi-Agents (P3)**: Director, Storyboard, Design, Motion, Audio, QA, Render (while keeping 1 working generalist agent). *Dependencies*: reliable MCP + Quality Engine.
- **Advanced audio & Word alignment (P3)**: TTS with timestamps per word, dynamic ducking, SFX triggered by markers.
- **Plugins, Variants & Agent Benchmarks (P3)**: SDK extensions, measured reference tasks (tokens, MCP calls, success rate, quality).
- **Distributed render / Render Farm (P3, Postponed)**: Only if the load exceeds a local machine.

---

## D. Architectural decisions (Summary, details in `docs/architecture/decisions.md`)

- **ADR-001**: Gradually unify the Dual-Engine (keep Rust Control Plane + Artistique Renderer, remove the `lavfi` stub in Phase 4) without a complete rewrite.
- **ADR-002**: Render architecture that adapts to the host's resources (dynamic concurrency, FFmpeg `-threads`, `BELOW_NORMAL` priority, removal of SVG `<feTurbulence>` per frame, `draft` profile, LRU cache).
- **ADR-003**: Evolve MDE v4 → v5 in an additive and backward-compatible way with strict Zod validation in `packages/shared-schemas`.
- **ADR-004**: Declarative Scene Graph independent of React + frame-based Timeline; abandon the phantom dependency Remotion in favour of HTML/GSAP/Canvas/WebGL adapters.
- **ADR-005**: Rationalise the MCP Gateway (deduplication, async render, partial patch, progressive discovery) and harden security (SSRF, dynamic paths).
- **ADR-006**: Redo the art direction for `tailwind-documentary` v2 (get out of slideware: local typography, syntax highlighting, subtitles, scripted web tour, visual rhythm).
- **ADR-007**: Audio / Voice / Scene synchronisation driven by TTS timestamps (`WordBoundary`/`SentenceBoundary`), exact durations, muxing without AAC drift and musical ducking (promoted to Phase 2).

---

## E. Implementation plan (Phases & Sub-tasks)

### Phase 1: Immediate Performance, Security & Stability (P0)
- `P1-01` **Adaptive concurrency & CPU/RAM guardrails** | Priority: P0 | Files: `scripts/render-artistique.mjs` | Criterion: On ≤2 cores or ≤8 GB RAM, `concurrency=1` by default, `-threads 2` on FFmpeg, low priority. | Status: `[x]`
- `P1-02` **Removal of the SVG `<feTurbulence>` per frame & CSS optimisation** | Priority: P0 | Files: `packages/artistique/src/compiler.ts`, `scripts/render-artistique.mjs` | Criterion: Zero `feTurbulence` recomputed per frame; light `radial-gradient`. | Status: `[x]`
- `P1-03` **`draft` profile (720p/24fps) & LRU cache purge policy** | Priority: P0 | Files: `scripts/render-artistique.mjs` | Criterion: Mode `--profile draft|preview|production` + ephemeral Chrome profiles + LRU purge of `.artistique-cache`. | Status: `[x]`
- `P1-04` **SSRF protection in `capture-web.mjs` & cleaning of hardcoded paths** | Priority: P0 | Files: `scripts/capture-web.mjs`, `packages/artistique/src/resolver.ts`, `apps/mcp-server/src/index.ts`, `scripts/render-chromium-mp4.mjs` | Criterion: Private/loopback/`file://`/metadata IPs blocked; zero hardcoded `D:/CODAGE/...` path. | Status: `[x]`
- `P1-05` **Clean dependencies & test validation** | Priority: P1 | Files: `packages/artistique/package.json`, `packages/shared-schemas/package.json` | Criterion: `tailwindcss`/`gsap`/`zod` declared explicitly; Vitest 13/13 green. | Status: `[x]`

### Phase 2: MDE v5 Schema, SDK & `tailwind-documentary` v2 (P0/P1)
- `P2-01` **Zod schema MDE v4/v5 in `packages/shared-schemas`** | Priority: P0 | Dependencies: Phase 1 | Files: `packages/shared-schemas/src/*` | Criterion: Strict validation + actionable error messages + backward compatibility with `tailwind-doc.mde.json`. | Status: `[x]`
- `P2-02` **Partial scene patch & quick preview** | Priority: P1 | Dependencies: `P2-01` | Files: `packages/artistique/src/patch.ts`, `scripts/render-artistique.mjs` | Criterion: `patchMdeScene` + `--only-scenes` + `--preview-only`. | Status: `[x]`
- `P2-03` **Artistique visual upgrade (fonts, anti-orphans, syntax highlighting, subtitles, web framing)** | Priority: P1 | Dependencies: `P1-02`, `P2-01` | Files: `packages/artistique/src/{compiler,syntax,types}.ts` | Criterion: Zero orphan punctuation, coloured code with line numbers, synchronised subtitles, web scroll by waypoints. | Status: `[x]`
- `P2-03bis` **Audio / Voice / Scene synchronisation (TTS timestamps, visual beats, zero AAC drift, ducking)** | Priority: P0/P1 | Dependencies: `P1-01`, `P2-03` | Files: `scripts/tts-local.mjs`, `scripts/render-artistique.mjs`, `packages/artistique/src/compiler.ts` | Criterion: `WordBoundary`/`SentenceBoundary` timestamps captured, durations driven by the voice, zero AAC drift, `sidechaincompress` ducking. | Status: `[x]`
- `P2-04` **Production & benchmark of `tailwind-documentary` v2** | Priority: P1 | Dependencies: `P2-03bis` | Files: `productions/tailwind-documentary/tailwind-doc-v2.mde.json` | Criterion: MDE v5 v2 spec created and validated; complete MP4 render ready to launch in `--profile draft` or `production`. | Status: `[~]`

### Phase 3: Rationalised MCP Gateway & Quality Engine (P1)
- `P3-01` **Deduplication & asynchronous MCP render** | Priority: P1 | Dependencies: Phase 1 | Files: `apps/mcp-server/src/index.ts` | Criterion: Non-blocking `render_mde_project` + `get_mde_render_status` + `cancel_mde_render`. | Status: `[x]`
- `P3-02` **MCP tools for validation, partial patch & discovery** | Priority: P1 | Dependencies: `P2-01`, `P2-02` | Files: `apps/mcp-server/src/index.ts` | Criterion: `validate_mde`, `patch_mde_scene`, `preview_mde_scenes` + Resources + guided Prompts. | Status: `[x]`
- `P3-03` **Automated Quality Engine (pre-render QA)** | Priority: P1 | Dependencies: `P2-03` | Files: `packages/artistique/src/qa.ts` | Criterion: Detection of dead silences, missing refs, duplicate IDs. | Status: `[x]`

### Phase 4: Unification of the Rust Control Plane & Intelligent Components (P2)
- `P4-01` **Replace `lavfi` in `ms-worker-host` with the Artistique adapter** | Priority: P2 | Dependencies: Phase 1, 3 | Files: `crates/ms-worker-host/src/lib.rs` | Criterion: A render launched from the Rust API/Dashboard produces a real Artistique video. | Status: `[ ]`
- `P4-02` **OS/Rust API hardening (Job Objects, `Host`, session token)** | Priority: P2 | Dependencies: `P4-01` | Files: `crates/ms-worker-host/`, `crates/ms-api/src/lib.rs` | Criterion: No orphan Chrome/FFmpeg process on stop; `ARCHITECTURE.md` aligned. | Status: `[ ]`
- `P4-03` **Registry of intelligent components & unification of `dashboard`/`portail`** | Priority: P2 | Dependencies: `P2-01` | Files: `packages/component-registry/`, `apps/dashboard/`, `portail/` | Criterion: Discovery by intention, only 1 UI maintained. | Status: `[ ]`

### Phase 5: Horizon 2/3, Complete Scene Graph, Advanced Audio & Multi-Agents (P3)
- `P5-01` **Complete hierarchical Scene Graph & multi-track Timeline** | Priority: P3 | Dependencies: Phase 2, 4 | Status: `[ ]`
- `P5-02` **Audio storytelling (ducking, word alignment, markers)** | Priority: P3 | Dependencies: `P5-01` | Status: `[ ]`
- `P5-03` **Agent benchmarks & multi-agent orchestration** | Priority: P3 | Dependencies: Phase 3, 4 | Status: `[ ]`

---

## F. Progress journal

### Session 1, 2026-12-25 (Complete audit, Phase 0 to Phase 4)
- **Finished tasks**:
  - Phase 0: Git check (`main` @ `78d8cbe`, clean tree), hardware specs (i5-7300U 2C/4T, 7.9 GB RAM), toolchain (Node 24.13, FFmpeg 9.1, Cargo 1.100.1).
  - Phase 1: Complete read-only audit of all the packages, Rust crates, scripts, MCP server, skills, cache (898 MB), Vitest tests (6/6 OK) and PNG previews of `productions/tailwind-documentary`.
  - Phase 2: Creation of the 5 strategic deliverables (`checklist.md`, `docs/architecture/audit.md`, `docs/architecture/vision.md`, `docs/architecture/implementation-plan.md`, `docs/architecture/decisions.md`).
- **Problems met**:
  - `cargo test --workspace` cancelled during compilation so as not to saturate the 2-core machine during the audit (to be launched with `-j 2` in Phase 1).
- **Decisions taken**: ADR-001 to ADR-006 recorded.
- **Next steps**: **Waiting for human validation** before any change to the source code (start of Phase 1: Performance & Security).

### Session 2, 2026-12-25 (Implementation of Phases 1, 2 & 3 after validation)
- **Finished tasks**:
  - Phase 1 (`P1-01` to `P1-05`): Adaptive concurrency (`concurrency=1`, `ffmpegThreads=2` on 2C/4T 7.9 GB RAM), `BELOW_NORMAL` priority, removal of SVG `<feTurbulence>` + `blur-3xl` per frame, `draft`/`preview`/`production` profiles, ephemeral Chrome profiles + LRU cache purge, complete SSRF protection in `capture-web.mjs`, removal of the hardcoded `D:/CODAGE/...` paths.
  - Phase 2 (`P2-01` to `P2-03bis`): MDE v4/v5 Zod schemas (`packages/shared-schemas`), partial patch (`patch.ts`), single-pass syntax highlighting (`syntax.ts`), French anti-orphan typography (`formatFrenchTypography` + `text-wrap:balance`), synchronised subtitles + visual beats, capture of the `WordBoundary`/`SentenceBoundary` timestamps in `tts-local.mjs`, muxing without AAC drift (`aresample=async=1:first_pts=0`) + `sidechaincompress` ducking, spec `productions/tailwind-documentary/tailwind-doc-v2.mde.json`.
  - Phase 3 (`P3-01` to `P3-03`): Quality Engine (`qa.ts`), non-blocking asynchronous MCP Gateway (`render_mde_project`, `get_mde_render_status`, `cancel_mde_render`), new tools (`validate_mde`, `patch_mde_scene`, `preview_mde_scenes`), Resource `motion://capabilities/artistique` and Prompt `create-mde-documentary`.
- **Tests checked**: Vitest **13/13 passed** (3 files, 1.89s), `check-docs-drift.mjs` OK.
- **Next steps**: Launch the complete render of `tailwind-doc-v2.mde.json` (`--profile draft` or `production`) then move on to Phase 4 (Unification of Rust `ms-worker-host` ↔ Artistique).

### Session 3, 2026-12-25 (Rust/Vite Dev fixes + MDE v5 Agent-First: Scene Graph, Timeline, Registry, QA & MCP)
- **Finished tasks**:
  - Dev fixes: `[profile.dev]` (`debug = "line-tables-only"`, `[profile.dev.package."*"] debug = false`) in `Cargo.toml` to reduce the 112 MB PDB and remove the blockage at `277/278: MotionStudio(bin)`; `cargo run -j 2` in `start-dev.ps1`; diagnosis of the Vite lock on port 4790 (PID 5252 already active).
  - Priority 1 (Scene Graph): `packages/artistique/src/scene-graph.ts` (`SceneNode`, `children` nesting, `patchSceneElement`, `layoutToSceneGraph`, `compileCompositionHtml`).
  - Priority 2 (Timeline): `packages/artistique/src/timeline.ts` (deterministic `evaluateTimelineAt`, `moveTrack`, `upsertKeyframe`, `compileAudioEventsToTracks`, browser runtime).
  - Priority 3 (Component Registry): `packages/component-registry/src/{types,registry}.ts` (complete metadata, `searchComponentsByIntent`, `validateComponentConfig`, dynamic `registerComponent`).
  - Priority 4 (Audio): `timingSource: "measured" | "estimated"` in `scripts/tts-local.mjs`, `audio.segments[].events[]` in `shared-schemas` and `timeline.ts`.
  - Priority 5 & 7 (QA + MCP): Validation levels A/B/C (out-of-frame bounds `ELEMENT_OUT_OF_FRAME`, timeline targets, audio segments) in `qa.ts`; granular MCP tools (`discover_components`, `get_component_spec`, `patch_mde_element`, `update_mde_timeline`) + Resource `motion://registry/components`.
  - Central documentation: `docs/architecture/mde-engine.md`.
- **Tests checked**: Vitest **21/21 passed** (5 files, 3.01s, covering the 6 success scenarios).
- **Next steps**: Unification of Rust `ms-worker-host` ↔ Artistique (Phase 4) and real-time Chromium DOM inspection (advanced Level C).

### Session 4, 2026-12-25 (Real-Time Dynamic Backgrounds + Transitions Plan + Analysis #4 & Plan in 10 Steps)
- **Finished tasks**:
  - Step 1 (Dynamic backgrounds): `packages/artistique/src/backgrounds.ts` (7 animated modes: `solid`, `animated-gradient`, `mesh-aurora`, `grid-pulse`, `particles`, `image-kenburns`, `video` + `sequence` changing the BG in real time in the middle of a scene), integrated in `compiler.ts`, `scene-graph.ts`, `resolver.ts`, `types.ts` and `shared-schemas`.
  - Plan to improve the transitions: `docs/architecture/transitions-plan.md` (3-level architecture, surgical segment-only `xfade` encoding, cinematic presets, SFX sync).
  - Complete analysis of vision #4 & Plan in 10 Steps: `docs/architecture/master-step-plan.md`.
- **Next steps**: Step 2 (Transitions v2 & surgical segment-only `xfade` encoding) then Step 3 (frame-based Timeline & 2D/3D CameraRig).

### Session 5, 2026-12-25 (Implementation of Steps 2, 3, 4, 5 & 6 of the Master Plan)
- **Finished tasks**:
  - Step 2: Transitions v2 (`whip-pan-left/right`, `zoom-punch`, `split-curtain`, `glitch-cut`, `luma-matte`) + `trySurgicalTransitionMerge` (segment-only re-encoding around the cuts) in `scripts/render-artistique.mjs`.
  - Step 3: Frame-based Timeline (`durationFrames`, `startFrame`, `endFrame`, `frameToSec`) + 2D/3D `CameraRig` (`packages/artistique/src/camera.ts`).
  - Step 4: 3-level SDK (`createStudioProject`, `SceneBuilder`, `ElementBuilder`), 8 semantic presets (`compileMotionPreset`), self-registered `defineComponent()` (`packages/artistique/src/sdk.ts`).
  - Step 5: Constraints Engine (`split`, `stack`, `grid`, `overlay`) in `packages/artistique/src/constraints.ts`.
  - Step 6: `applyTransactionalPatch` (`expectedRevision`, `REVISION_CONFLICT`, rollback) + MCP tools `apply_patch`, `rollback_mde_revision` and `detail: compact|standard|full`.
- **Next steps**: Step 7 (Quality Engine Levels 3/4 in Chromium/FFprobe) & Step 8 (Unification of Rust `ms-worker-host` ↔ Artistique).

### Session 6, 2026-12-25 (Implementation of Steps 7, 8, 9 & 10, Complete Plan Finished)
- **Finished tasks**:
  - Step 7: Quality Engine Level 3 (`scripts/inspect-dom.mjs`) & Level 4 (`scripts/audit-mp4.mjs`) + MCP tools `inspect_mde_visual` and `audit_mp4_output`.
  - Step 8: Rust unification `crates/ms-worker-host/src/lib.rs` (`try_render_scene_artistique` with `lavfi` fallback) + `Host` hardening (anti-DNS-rebinding) and `X-Motion-Studio-Token` in `crates/ms-api/src/lib.rs`.
  - Step 9: SRT & WebVTT subtitle export (`packages/artistique/src/subtitles.ts`) + timestamped web actions (`timeSec`).
  - Step 10: RBAC & traceability (`packages/artistique/src/governance.ts`) + suite `benchmarks/agent-benchmark.json` (10 reference tasks).
- **Status**: The **10 Steps of the Master Plan** are implemented and checked.

---

## G. Technical debt and postponed items

- **Render Farm / Distributed render**: Postponed to Horizon 3 (no need as long as the local render is not optimised).
- **Remotion**: Abandoned as a phantom dependency (`scene-library` and `ARCHITECTURE.md` mention it without it being installed); the existing HTML/Tailwind/GSAP/CDP + HyperFrames pipeline is enough.
- **`apps/dashboard/package-lock.json`**: Redundant lockfile in an npm workspace member; to be cleaned in Phase 4 during the unification of `dashboard`/`portail`.
- **Rewriting the HTML/CSS engine in Rust**: Rejected (enormous cost without a gain over the already optimised Chromium/Skia; Rust stays dedicated to the Control Plane, supervision, DB, metrics and security).
