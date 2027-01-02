# Optimised Implementation Plan: Motion Studio

> This plan respects the 7 principles of evolution: do not rewrite everything, handle dependencies in the right order, prioritise the foundations, deliver gradually, measure before/after, preserve compatibility and limit complexity.

---

## Overview of the Phases

```
Phase 1 (P0): PC Performance + SSRF Security + Portability
   ↓
Phase 2 (P0/P1): MDE v5 Schemas + Partial Patch + Visual Upgrade + Tailwind Documentary v2
   ↓
Phase 3 (P1): MCP Gateway Rationalisation (Async) + Automated Quality Engine
   ↓
Phase 4 (P2): Rust Control Plane ↔ Artistique Renderer Unification + Component Registry
   ↓
Phase 5 (P3): Complete Scene Graph + Audio Storytelling + Multi-Agents & Benchmarks
```

---

## Phase 1: Immediate Performance, Security & Stability (P0)

**Goal**: Make the video build smooth on the target machine (2 cores / 7.9 GB RAM), eliminate the SSRF flaws and the hardcoded paths.

| ID | Task | Files | Acceptance criteria | Tests required |
|---|---|---|---|---|
| `P1-01` | **Adaptive concurrency & CPU/RAM cap**: compute `concurrency` through `os.availableParallelism()` and `os.freemem()` (1 worker by default on ≤2 cores or ≤8 GB RAM), add `-threads 2` on all FFmpeg calls, launch Chrome/FFmpeg at low priority (`BELOW_NORMAL`). | `scripts/render-artistique.mjs` | PC stays smooth during the build; no more RAM/swap saturation. | Unit test of the concurrency computation + benchmark of a 3-scene build. |
| `P1-02` | **Eliminate the per-frame SVG `<feTurbulence>`**: replace the real-time SVG filter with a pre-computed grain texture (light PNG/CSS) or an optional FFmpeg filter; lighten the costly `blur-3xl`. | `packages/artistique/src/compiler.ts`, `scripts/render-artistique.mjs` | Zero `<feTurbulence>` in the animated DOM; time/frame reduced ≥40%. | Test of the generated HTML (`artistique.test.ts`) + ms/frame measurement before/after. |
| `P1-03` | **`draft` / `preview` / `production` profiles & LRU cache purge**: support `--profile` (e.g. `draft`: 1280×720 @ 24fps, `ultrafast`, `crf 26`) and limit the size of `.artistique-cache` (LRU cleaning + temporary Chrome profiles). | `scripts/render-artistique.mjs` | `draft` build ≥2.5x faster; bounded cache (e.g. ≤500 MB). | CLI test `--profile draft` + cache eviction test. |
| `P1-04` | **SSRF protection & removal of hardcoded paths**: block private IPs (`127.0.0.0/8`, `10.0.0.0/8`, `169.254.169.254`, `::1`, `file://`), validate redirects; resolve paths through `import.meta.url` instead of `D:/CODAGE/...`. | `scripts/capture-web.mjs`, `packages/artistique/src/resolver.ts`, `apps/mcp-server/src/index.ts`, `scripts/render-chromium-mp4.mjs` | Any internal/private URL is rejected with a clear error; zero `D:/CODAGE` path left. | SSRF unit tests (allowed vs blocked URLs). |
| `P1-05` | **Explicit dependencies & validation of the Rust tests**: declare `tailwindcss` and `gsap` in `packages/artistique/package.json`; validate `cargo test --workspace -j 2`. | `packages/artistique/package.json` | Vitest and Cargo suites 100% green. | `vitest run` + `cargo test --workspace -j 2`. |

---

## Phase 2: MDE v5 Schema, Partial Patch & `tailwind-documentary` v2 (P0/P1)

**Goal**: Make the data contract reliable for AIs and prove the leap in quality on `tailwind-documentary` v2.

| ID | Task | Dependencies | Files | Acceptance criteria |
|---|---|---|---|---|
| `P2-01` | **MDE v4/v5 Zod schema**: implement strict validation in `packages/shared-schemas` with actionable errors (field, rule, suggested correction) and transparent v4→v5 migration. | Phase 1 | `packages/shared-schemas/src/*` | `tailwind-doc.mde.json` valid in v4; validation errors clear for an LLM. |
| `P2-02` | **Partial scene patch**: utility `patchMdeScene(spec, sceneId, patch)` + `--only-scenes <ids>` / `--preview-only` to render again only a changed scene. | `P2-01` | `packages/artistique/src/*`, `scripts/render-artistique.mjs` | Changing 1 scene out of 24 = 23 cache hits, 1 single render. |
| `P2-03` | **Artistique visual upgrade**: local editorial fonts (zero `Segoe UI`), `text-wrap: balance` (anti-orphans), syntax highlighting of code/diff blocks, synchronised subtitles, web scroll waypoints + callouts, readable chart scales, varied visual rhythms. | `P1-02`, `P2-01` | `packages/artistique/src/compiler.ts`, `packages/artistique/src/types.ts` | Previews without orphans, coloured code, readable subtitles, framed web capture. |
| `P2-03bis` | **Audio / Voice / Scene Synchronisation Engine**: capture the `WordBoundary`/`SentenceBoundary` timestamps in `tts-local.mjs` (`.timing.json` cache), drive the scene duration from the real voice (+0.5 s of breathing space instead of an oversized `minDuration`), synchronise the visual reveals & subtitles with these timestamps, eliminate AAC drift (`aresample=async=1:first_pts=0`, offsets aligned to the frame), remove the SFX/GSAP-exit/`xfade` collision and add music ducking (`sidechaincompress`). | `P1-01`, `P2-03` | `scripts/tts-local.mjs`, `scripts/render-artistique.mjs`, `packages/artistique/src/compiler.ts` | Zero unintended dead silence, zero A/V drift over 10+ min, elements revealed at the rhythm of the voice, clean ducking. |
| `P2-04` | **Production of `tailwind-documentary` v2**: rewrite/enrich the storyboard and produce v2 with the optimised engine and the audiovisual sync. | `P2-03bis` | `productions/tailwind-documentary/*` | Complete render without a critical slowdown of the PC; voice/scene sync and previews validated. |

---

## Phase 3: MCP Gateway Rationalisation & Quality Engine (P1)

**Goal**: Make the MCP interface smooth, non-blocking and self-checked for AI agents.

| ID | Task | Dependencies | Files | Acceptance criteria |
|---|---|---|---|---|
| `P3-01` | **Deduplication & asynchronous MCP render**: merge `render_artistique_video` and `render_mde_project` into one consistent tool that returns a `job_id` immediately, with tracking/cancellation. | Phase 1 | `apps/mcp-server/src/index.ts` | Zero 15 min blocking timeout; clean cancellation. |
| `P3-02` | **MCP tools for validation, patch & discovery**: add `validate_mde`, `patch_scene`, `preview_scene`, `list_layouts`; expose the MDE schemas and palettes as MCP Resources + guided Prompts. | `P2-01`, `P2-02` | `apps/mcp-server/src/index.ts` | An agent can validate, preview and correct 1 scene in ≤3 MCP calls. |
| `P3-03` | **Automated Quality Engine**: checks before the render (existing media, durations, ratios) and DOM inspection in Chromium (detection of overflow, truncated text, elements out of frame). | `P2-03` | `packages/artistique/src/qa.ts` | Compact JSON report listing the defects before the final MP4 export. |

---

## Phase 4: Rust Control Plane Unification & Intelligent Components (P2)

**Goal**: Remove the Dual-Engine Split and align the architecture with `docs/ARCHITECTURE.md`.

| ID | Task | Dependencies | Files | Acceptance criteria |
|---|---|---|---|---|
| `P4-01` | **Artistique adapter in `ms-worker-host`**: replace `render_scene_ffmpeg` (`lavfi`) with the supervised invocation of the Artistique engine, with progress reported back. | Phase 1, 3 | `crates/ms-worker-host/src/lib.rs` | A render started through the Rust API produces a real Artistique video. |
| `P4-02` | **Rust OS/API hardening**: Windows Job Objects (zero orphan processes), `Host` validation + local session token in `ms-api`. | `P4-01` | `crates/ms-worker-host/`, `crates/ms-api/src/lib.rs` | Closing the runtime cleanly kills all the Chrome/FFmpeg children. |
| `P4-03` | **Intelligent Component Registry & single UI**: enrich `packages/component-registry` (4 families, discovery by intent); unify `apps/dashboard` and `portail` (remove the duplication and `apps/dashboard/package-lock.json`). | `P2-01` | `packages/component-registry/`, `apps/dashboard/`, `portail/` | 1 single UI maintained; component search by intent operational. |

---

## Phase 5: Horizon 2/3, Complete Scene Graph, Advanced Audio & Multi-Agents (P3)

- `P5-01`: Complete hierarchical Scene Graph (parent/child, constraints, cameras) & frame-based multi-track Timeline.
- `P5-02`: Audio storytelling (dynamic ducking, word-by-word alignment, visual events on audio markers).
- `P5-03`: **Agent Benchmark** suite (8 reference tasks measuring tokens, MCP calls, render time, success rate) and optional multi-agent orchestration.

---

## Migration Strategy & Risks

- **MDE v4 → v5 compatibility**: An adapter `normalizeMdeSpec()` automatically converts any `$schema: "mde/v4"` file into an internal v5 representation without breaking `tailwind-doc.mde.json`.
- **Risk 1 (Visual regression)**: Mitigated by snapshot/preview tests on `tailwind-documentary` before/after each phase.
- **Risk 2 (Resource contention)**: Mitigated from `P1-01` by the dynamic CPU/RAM cap and the `draft` profiles.
- **Risk 3 (Over-engineering)**: Each phase delivers a measurable and verifiable gain before starting the next.
