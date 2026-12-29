# Motion Studio: Living Development Checklist

> **Role of this file**: single source of truth for the context of progress. To be reread at the start of each session and updated at the end of each validated step.

## Current Context
- **Validated architecture**: **Option A** — Rust daemon `MotionStudio.exe` (Windows System Tray + Axum HTTP/WS/SSE on `127.0.0.1` + SQLite/SQLx + Windows Job Objects) + Web Dashboard React 19/Vite 8/Tailwind v4 + managed Node.js Worker (Remotion + GSAP + Motion + Three.js + Lottie + Lucide + Tailwind v4 + optional HyperFrames adapter) + TypeScript MCP server.
- **GitHub repository**: `https://github.com/inovachrist-eng/motion-design-everything.git` (branch `main`).
- **Mandatory CI rule**: before moving to the next phase, always check that the GitHub Actions workflows **`CI`** and **`Docs Drift Check`** are 100% green (`conclusion: success`).
- **Active phase**: **Phases 0 to 9 complete and validated** — Ready for the release tag `v0.1.0` (awaiting user validation).

---

## Phase 0: Complete Audit
- [x] **P0-01** Audit of the local repository and of the GitHub repository (`isEmpty: true`, no local `.git`).
- [x] **P0-02** Audit of the Windows toolchain (`rustc 1.100.1`, `node v24.13.0`, `npm 11.10.0`, `ffmpeg 9.1`, `gh`).
- [x] **P0-03** Complete audit of the skill `D:\CODAGE\mapper\.agent\skills\vision-frontend` (7 files).
- [x] **P0-04** Comparative study of Option A (Rust Daemon + Web App) vs Option B (Tauri 2) → **Option A validated**.
- [x] **P0-05** Hybrid Rust ↔ Node.js mapping that preserves all the frontend libraries (`gsap`, `@gsap/react`, `motion`, `three`, `lottie-react`, `lucide-react`, `tailwindcss`, `hyperframes`).

## Phase 1 & 2: Design, Planning & Monorepo Structure
- [x] **P1-01** Write `docs/ARCHITECTURE.md` (Option A, Rust ↔ Node.js bridge, Blue/Green/Black Design System).
- [x] **P1-02** Write `docs/DATA_MODEL.md` (SQLite schema, immutable versions, metrics).
- [x] **P1-03** Write `docs/MCP_SPECIFICATION.md` (compact tools, resources, prompts, security).
- [x] **P1-04** Write `docs/SKILLS_SPECIFICATION.md` (12 progressive skills + registry).
- [x] **P1-05** Write `docs/PERFORMANCE_PLAN.md` and `docs/OBSERVABILITY.md`.
- [x] **P2-01** Write `docs/DOCUMENTATION_STRATEGY.md`, `docs/doc-map.json`, `docs/ROADMAP.md`, `docs/IMPLEMENTATION_PLAN.md`.
- [x] **P2-02** Set up the Monorepo (Cargo workspace `crates/*` + npm workspaces `apps/*`, `packages/*` + migration `frontend/` → `apps/dashboard/`).
- [x] **P2-03** Check `cargo check --workspace` and `npm run build` in `apps/dashboard`.
- [x] **P2-04** First atomic commit and push to `origin/main`.

## Phase 3: Technical Foundation (`MotionStudio.exe` + API + SQLite)
- [x] **P3-01** Implement `ms-core` (domain types, config, path validation, allowlist, typed errors `thiserror`, unit tests).
- [x] **P3-02** Implement `ms-db` (SQLite + SQLx + migrations `0001_init.sql` Workspaces, Projects, BrandKits, Assets, ProjectHistory, in-memory tests).
- [x] **P3-03** Implement `ms-api` (Axum on `127.0.0.1:PORT`, Origin/CSRF protection, `x-request-id`, structured JSON errors `{code, message}`, CRUD Workspaces/Projects/History, WebSocket `/api/ws`, static service of `apps/dashboard/dist`, integration tests).
- [x] **P3-04** Implement `ms-runtime` (`MotionStudio.exe`, Windows System Tray, no console in release, `tracing` panic hook, clean stop, `--headless`).
- [x] **P3-05** First instrumentation `ms-metrics` (system CPU/RAM + `MotionStudio.exe` + API latency/requests, unit tests).
- [x] **P3-06** Connect `apps/dashboard` to the Rust API (Blue/Green/Black Design System + CRUD Workspaces/Projects/History + live WebSocket + Vitest tests).
- [x] **P3-07 (DevOps)** Addition of `start-dev.ps1` (inspired by Mapper), `.github/workflows/ci.yml` (`fmt`, `clippy -D warnings`, `cargo test`, `vitest`, Windows smoke test) and `rustfmt.toml`.
- **Phase 3 exit criterion**: Validated (`MotionStudio.exe` compiled, live smoke test OK, `cargo test` & `vitest` green).

## Phase 4: Video Engine (Remotion + Node.js Worker + FFmpeg)
- [x] **P4-01** Implement `ms-worker-host` (`RenderManager`, cache by SHA-256 scene hash, clean cancellation, FFmpeg concatenation).
- [x] **P4-02** Implement `packages/video-engine` (BrandKit tokens, deterministic GSAP bridge `syncGsapToFrame`, profiles `draft`/`preview`/`production`/`high_quality`).
- [x] **P4-03** Implement `packages/scene-library` (4 templates: `hero-title`, `feature-showcase`, `metrics-pulse`, `outro-cta`) + `apps/render-worker` (typed worker protocol).
- [x] **P4-04** Implement migration `0002_video_engine.sql` + API endpoints `/videos`, `/scenes`, `/versions`, `/render`, `/jobs`, `/renders` + immutable versions/renders.
- **Phase 4 exit criterion**: Validated (2 independent projects, 3 real MP4 files checked with `ffprobe`, immutable versions `v1`/`v2` without overwriting and cache hit validated).

## Phase 5: Component Intelligence
- [x] **P5-01** Implement `ms-analyzer` (fast tree scan, `package.json`, CSS/Tailwind tokens, indexing of React/TSX components, SHA-256 fingerprints).
- [x] **P5-02** Multi-criteria similarity scoring (`score_components` / `compare_scans`, thresholds ≥ 80% `abstract` / 55–79% `adapter` / < 55% `keep_separate`).
- [x] **P5-03** SQLite Registry persistence (`0003_component_registry.sql` + `ms-db/src/components.rs`) + `packages/component-registry` (isolated BrandKit adapters) + endpoints `/api/projects/{id}/scan`, `/api/components/compare`, `/api/components/registry`.
- **Phase 5 exit criterion**: Validated (multi-project tests `SaaS Dark` vs `Ecom Light` with isolated BrandKits and `SharedButton` convergence ≥ 80%).

## Phase 6: MCP Server & AI Skills
- [x] **P6-01** Implement `apps/mcp-server` (15 compact tools validated with Zod, strict pagination, minified JSON outputs, Vitest tests + CI `verify_mcp`).
- [x] **P6-02** Expose MCP Resources (`motion://skills/registry`) and MCP Prompts (`produce-video-from-project`).
- [x] **P6-03** Write the 12 progressive Skills in `skills/*/SKILL.md` and activate `skills/registry.json` + `impeccable` pass (`clarify` + `polish`) on `apps/dashboard`.
- **Phase 6 exit criterion**: Validated (MCP + 12 Skills tested + localhost Studio polished for human use).

## Phase 7: Advanced Observability & Optimisation
- [x] **P7-01** Windows system collection + in-memory ring buffer (`ms-metrics`) + SQLite retention (`0004_observability.sql` + `ms-db/src/metrics.rs`).
- [x] **P7-02** Render comparator (`compare_renders`), regression detection (> 20% duration/RAM, > 30% size) and optimisation assistant (`generate_recommendations`, `/api/videos/{id}/compare`, `/api/recommendations`, MCP tools `compare_performance` & `generate_optimization_report`).
- **Phase 7 exit criterion**: Validated (unit test proving the detection of a regression of +60% duration / +40% RAM and the generation of 2 justified recommendations).

## Phase 8: Complete Dashboard
- [x] **P8-01** Operational views connected to the Rust runtime: Studio & Projects (Workspaces, Projects, Videos, Scenes, MP4 Renders, History), shared Components & cross-project Comparator, Ring Buffer Monitoring & Recommendations, AI Agents & MCP (copy of the stdio config).
- [x] **P8-02** `vision-frontend` + `impeccable` discipline (`clarify` + `polish`): Blue/Green/Black palette, `tabular-nums`, `lucide-react`, accessible modals (`Échap`), zero fictitious data.

## Phase 9: Quality, CI/CD & Windows Release
- [x] **P9-01** Complete GitHub Actions CI (`verify_rust`, `verify_dashboard`, `verify_mcp`, `smoke_runtime_windows`) + `Docs Drift Check` + `CHANGELOG.md` + `CONTRIBUTING.md`.
- [x] **P9-02** Workflow `.github/workflows/release-windows.yml` (packaging `MotionStudio-windows-x64.zip` + `SHA256SUMS.txt`). Tag `v0.1.0` awaiting user validation (Rule 10).

## Phase 10: V3 Upgrade (Human Neural Voice & `@motion-studio/artistique` SDK)
- [x] **V3-01** Human neural speech synthesis (`msedge-tts`, 40+ free languages) + offline fallback + external OpenAI/ElevenLabs API + redesign of the `/voice` UI.
- [x] **V3-02** SDK `@motion-studio/artistique` (`packages/artistique/`): offline Tailwind CSS v4, Lucide SVG icons, auto GSAP, themes `light-editorial` (`#FFFFFF`) and `dark-studio`.
- [x] **V3-03** Chunked SHA-256 render engine (`scripts/render-artistique.mjs`) for long videos (2 min → 1h+) + MCP tool `render_artistique_video` + skill `artistique-sdk`.

## Phase 11: V4 Cinematic Documentary Engine (`.mde.json` + Playwright + 3D Tailwind v4)
- [x] **V4-01** `.mde.json` format with secured Dependency Injection (`packages/artistique/src/resolver.ts`), 8 documentary 3D Tailwind v4 layouts (`browser-tour`, `code-evolution`, `data-chart`, `cinema-title`, `collage-nostalgia`, `quote-cinema`).
- [x] **V4-02** Light media engine (`packages/media-engine`, `scripts/capture-web.mjs` through `playwright-core`, `scripts/search-stock-media.mjs`) + MCP tools `capture_webpage`, `search_stock_media`, `render_mde_project`.
- [x] **V4-03** Parallel render engine (`--concurrency 3`, JPEG pipe q=92, EBU R128 audio `-16 LUFS`, FFmpeg transitions `xfade` + `acrossfade`) + skill `documentary-director`.
- [x] **V4-04** Tailwind CSS documentary pilot (`productions/tailwind-documentary/tailwind-doc.mde.json`) produced through the MCP with real Playwright captures (`tailwindcss.com`, `mapper.isinova.site`).


## MDE v5 Agent-First & Hardware Optimisations
- [x] Steps 1 to 10 of the Master Plan (`docs/architecture/master-step-plan.md`) implemented and checked (30+ Vitest tests, Rust `ms-worker-host` + `ms-api` validated).
- [x] Auto-detection of the hardware encoder (`h264_qsv`/`h264_nvenc`/`h264_amf`/`libx264`), web capture cap `2400px`, `optimizeForSpeed: true`.
- [x] Detailed tracking kept in `checklist.md`.
