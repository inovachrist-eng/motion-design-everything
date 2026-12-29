# Detailed Implementation Plan: Motion Studio

| ID | Phase | Goal | Dependencies | Main files | Difficulty | Risks | Acceptance criterion & Tests |
|---|---|---|---|---|---|---|---|
| `P3-01` | 3 | Domain foundation & path security | Phase 2 | `crates/ms-core/` | Medium | Windows path traversal (`\\?\`, symlinks) | Unit tests of canonicalisation + allowlist |
| `P3-02` | 3 | SQLite database + SQLx migrations | `P3-01` | `crates/ms-db/` | Medium | Concurrent SQLite locks | WAL mode enabled, CRUD tests + migration rollback |
| `P3-03` | 3 | Local Axum API + WS + auth | `P3-02` | `crates/ms-api/` | Medium | CSRF / DNS rebinding | HTTP CRUD tests + rejection of an external Origin |
| `P3-04` | 3 | Executable `MotionStudio.exe` + Tray | `P3-03` | `crates/ms-runtime/` | High | Clean closing without a console | Startup < 500 ms, opening of the browser, clean stop |
| `P3-05` | 3 | 1st metrics instrumentation | `P3-03` | `crates/ms-metrics/` | Low | Collection overhead | Endpoint `/api/metrics/live` < 1.5% CPU |
| `P3-06` | 3 | Connected dashboard (Workspaces/Projects) | `P3-03` | `apps/dashboard/` | Medium | Consistency of the design tokens | Working CRUD in the browser + `npm run build` |
| `P4-01` | 4 | Node.js Worker supervisor + Job Objects | `P3-04` | `crates/ms-worker-host/` | High | Orphan Chromium processes | Kill/cancel test without a leftover process |
| `P4-02` | 4 | Remotion runtime + GSAP/Three/Lottie | `P4-01` | `packages/video-engine/`, `apps/render-worker/` | High | React 19 / Vite 8 compatibility | Frame-exact render prototype validated |
| `P4-03` | 4 | Scene library + render profiles | `P4-02` | `packages/scene-library/` | Medium | FPS / font drift | 2 MP4 files in 2 independent projects |
| `P4-04` | 4 | SHA-256 scene cache + FFmpeg concat | `P4-03` | `crates/ms-worker-host/` | Medium | Incompatible FFmpeg streams | Time gain measured on a partial re-render |
| `P5-01` | 5 | External project scanner & BrandKit | `P3-02` | `crates/ms-analyzer/` | Medium | Large `node_modules` repositories | Incremental scan by fingerprint < 2s |
| `P5-02` | 5 | Similarity scoring + Registry + Adapters | `P5-01` | `packages/component-registry/` | High | Over-abstraction | 1 component shared between 2 projects validated |
| `P6-01` | 6 | Compact MCP server (core) | `P4-03` | `apps/mcp-server/`, `packages/shared-schemas/` | Medium | Answers too verbose | Zod schema tests + E2E agent workflow |
| `P6-02` | 6 | 12 progressive Skills + registry | `P6-01` | `skills/` | Medium | Redundant instructions | Format validation + `list_skills`/`get_skill` |
| `P7-01` | 7 | Complete Windows collection + comparator | `P3-05`, `P4-04` | `crates/ms-metrics/` | High | Heterogeneous GPUs | Detection of a RAM/duration regression on a benchmark |
| `P8-01` | 8 | 15-screen Dashboard (Blue/Green/Black) | `P7-01` | `apps/dashboard/` | High | UX / responsive debt | `vision-frontend` audit ≥ 90/100 |
| `P9-01` | 9 | GitHub Actions CI + Windows Release | `P8-01` | `.github/workflows/` | Medium | Slow video tests in CI | Green CI + `MotionStudio.exe` artifact |
