# Complete Analysis of the Motion Studio Vision (#4) & Step-by-Step Implementation Plan

> In-depth analysis of the target architecture document (9 layers, 20 sections) against the actual verified state of the repository (Session 4), followed by a pragmatic execution plan in **10 Steps**.

---

## 1. Gap Analysis: Vision #4 vs the Actual Project (9 Layers)

| # | Layer (Vision #4) | Verified actual state | Main gap to close |
|---|---|---|---|
| **1** | **Agent Layer** | **Partial** (`skills/`: 14 skills) | Add the controlled semantic vocabulary (`cinematic-reveal`, `data-build`, etc.) and align the skills with MDE v5. |
| **2** | **MCP Gateway** | **Implemented (v1)** (`apps/mcp-server`, 26 tools, 3 Resources, 2 Prompts) | Add transactional `apply_patch` (`expectedRevision`, rollback), 3 levels of verbosity (`compact`/`standard`/`full`), roles/permissions. |
| **3** | **Artistique SDK** | **Partial** (`packages/artistique`: low/high-level functions) | Structure explicitly into 3 levels (`studio.*` / `scene.*` / `element.*`) + self-registering `defineComponent()`. |
| **4** | **Scene Graph** | **Implemented (v1)** (`scene-graph.ts`: nodes, `children`, `patchSceneElement`, `layoutToSceneGraph`) | Add `Constraints Engine` (`split`, `stack`, `grid`), Nested Scenes and dynamic Data Binding. |
| **5** | **Timeline Engine** | **Implemented (v1)** (`timeline.ts`: deterministic, `evaluateTimelineAt`, `moveTrack`, `upsertKeyframe`) | Switch to a native representation in **frames** (`durationFrames`, `startFrame`, `endFrame`) + 4 distinct durations. |
| **6** | **Composition Engine** | **Partial** (dynamic `backgrounds.ts` + 13 layouts + Scene Graph) | Add 2D/3D `CameraRig`, transitions v2 (segment-only `xfade`, match-cut) and responsive (`16:9`, `9:16`, `1:1`). |
| **7** | **Rendering Engine** | **Fragile (Dual-Engine)** (Node CDP/Playwright + disconnected Rust `lavfi`) | Unify `crates/ms-worker-host` → Artistique, Windows Job Objects, and a WebGL/Three.js adapter. |
| **8** | **Quality Engine** | **Implemented (Levels A/B/C static)** (`qa.ts`, `shared-schemas`) | Add real Level 3 (Chromium DOM inspection: bounding boxes, contrast) & Level 4 (audit of the final MP4: black frames, A/V sync) + iteration limits. |
| **9** | **Export Engine** | **Implemented (v1)** (adaptive `render-artistique.mjs`, profiles, ducking, LRU) | Add surgical encoding of transitions, SRT/VTT/ASS subtitles, and locking for reproducibility (versions/fonts/assets). |

---

## 2. Strong Points of Vision #4 to Adopt & Traps to Avoid

### To adopt without fail
1. **Differential `apply_patch` with `expectedRevision` & rollback**: essential to avoid massive JSON rewrites and multi-agent conflicts.
2. **Timeline in frames (`startFrame`/`endFrame`/`durationFrames`)**: eliminates floating-point rounding errors between Chromium and FFmpeg.
3. **3 levels of MCP verbosity (`compact`/`standard`/`full`)**: divides the tokens used by 3 to 5.
4. **Constraints Engine (`split`, `stack`, `grid`)**: the AI expresses a spatial intention instead of computing pixels.
5. **Self-registering `defineComponent()`**: turns Motion Studio into a real extensible platform.
6. **Iteration limits in the QA loop**: stops an agent from looping forever.

### Traps to avoid
1. **Do not split too early into 14 npm packages** (`@motion-studio/core`, `camera`, `layouts`, etc.): keep 4–5 consistent packages as long as the APIs evolve quickly.
2. **Do not build a Render Farm or 8 specialised agents** before the loop of 1 agent + Level 3/4 visual QA is beyond reproach.

---

## 3. Complete Implementation Plan in 10 Steps

| Step | Name | Concrete goal | Key files | Status |
|---|---|---|---|---|
| **Step 1** | **Real-Time Dynamic Backgrounds** | 7 animated modes (`mesh-aurora`, `grid-pulse`, `particles`, `image-kenburns`, `video`, `animated-gradient`) + `sequence` changing the background in real time in the middle of a scene. | `packages/artistique/src/backgrounds.ts`, `compiler.ts`, `scene-graph.ts`, `resolver.ts`, `shared-schemas` | **DONE** |
| **Step 2** | **Transitions v2 & Surgical Encoding** | Segment-only re-encoding around the cuts (4–6× faster), presets `whip-pan`/`zoom-punch`/`split-curtain`/`glitch-cut`/`luma-matte`. | `scripts/render-artistique.mjs`, `packages/shared-schemas/src/index.ts` | **DONE** |
| **Step 3** | **Frame-Based Timeline & 2D/3D CameraRig** | `durationFrames`, `startFrame`, `endFrame`, 4 explicit durations, `CameraRig` (`dolly-in`, `kenburns`, `orbit`, `whip-pan`, keyframes). | `packages/artistique/src/{timeline,camera}.ts` | **DONE** |
| **Step 4** | **3-Level SDK & `defineComponent()`** | High-Level (`createStudioProject`), Composition (`SceneBuilder`), Primitive (`ElementBuilder`), self-registering `defineComponent()`, 8 semantic presets. | `packages/artistique/src/sdk.ts`, `packages/component-registry/` | **DONE** |
| **Step 5** | **Constraints Engine, Responsive & Nested Scenes** | Constraint-based layouts (`split`, `stack`, `grid`, `overlay`), `16:9`/`9:16`/`1:1` formats. | `packages/artistique/src/constraints.ts`, `scene-graph.ts` | **DONE** |
| **Step 6** | **Transactional MCP `apply_patch` & 3 Levels** | `apply_patch` (`expectedRevision`, history, `rollback_mde_revision`, conflict detection) + `detail: "compact"|"standard"|"full"`. | `apps/mcp-server/src/index.ts`, `packages/artistique/src/patch.ts` | **DONE** |
| **Step 7** | **Quality Engine Levels 3 & 4** | Real DOM inspection in Chromium (`scripts/inspect-dom.mjs`) + audit of the final MP4 (`scripts/audit-mp4.mjs`) + MCP tools `inspect_mde_visual` / `audit_mp4_output`. | `scripts/{inspect-dom,audit-mp4}.mjs`, `apps/mcp-server/` | **DONE** |
| **Step 8** | **Rust ↔ Artistique Unification & OS Security** | Artistique bridge in `crates/ms-worker-host` (end of the `lavfi`-only stub), `Host` validation (anti-DNS rebinding) + `X-Motion-Studio-Token` in `ms-api`. | `crates/ms-worker-host/`, `crates/ms-api/` | **DONE** |
| **Step 9** | **Web Capture v2 & Audio Engine / Subtitles** | Timestamped web actions (`timeSec`) + subtitle export `generateSrt` / `generateVtt` (`packages/artistique/src/subtitles.ts`). | `packages/artistique/src/subtitles.ts`, `shared-schemas` | **DONE** |
| **Step 10** | **Multi-Agents, Permissions & Agent Benchmark** | RBAC roles (`viewer`/`editor`/`reviewer`/`renderer`/`admin`), `createAuditEntry`, and suite `benchmarks/agent-benchmark.json`. | `packages/artistique/src/governance.ts`, `benchmarks/` | **DONE** |
