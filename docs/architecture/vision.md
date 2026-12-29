# Strategic Vision over Three Horizons: Motion Studio

> Goal: gradually turn Motion Studio from a prototype with two disconnected engines into a **declarative, composable, fast and controllable environment for audiovisual creation by AI agents**.

---

## 1. Overall Vision

An AI agent must be able to go from an intention in natural language to a professional video without knowing the internal details of Chromium, FFmpeg or GSAP:

`Intention → Narrative structure → Scenes & Components → Animations & Audio → Strict validation → Quick preview → Visual inspection → Targeted patch → Final render`

Guiding principles:
- **Designed for LLMs**: controlled artistic vocabulary, strict schemas, compact MCP responses, partial patches.
- **Sparing with resources**: smooth even on a laptop with 2 cores / 8 GB RAM.
- **Extensible without over-engineering**: each abstraction solves a measured problem.

---

## 2. Strategy over Three Horizons

### Horizon 1, short term: Consolidate, Speed Up & Deliver v2
*Goal: have a base that is stable, fast, secure and visually credible.*
- **Performance P0**: Adaptive concurrency (1 worker by default on ≤2 cores / ≤8 GB RAM), capped FFmpeg `-threads`, `BELOW_NORMAL` priority, removal of the per-frame SVG `<feTurbulence>`, `draft` profile (720p/24fps), LRU purge of the cache.
- **Strict MDE validation**: Zod schemas in `packages/shared-schemas` with actionable error messages and MDE v4 backward compatibility.
- **Security & Portability**: Complete SSRF protection in `capture-web.mjs`, removal of all hardcoded absolute paths (`D:/CODAGE/...`).
- **Partial patch & Quick preview**: Change 1 scene without rendering the 23 others again; generate quick PNG previews.
- **Audio / Voice / Scene synchronisation (P0/P1, promoted to Horizon 1)**: Capture of the `WordBoundary`/`SentenceBoundary` timestamps of `msedge-tts`, durations driven by the real voice (no more dead silences), visual reveals & subtitles timed to the narration, muxing without AAC drift, music ducking and SFX without collisions.
- **Visual redesign (`tailwind-documentary` v2)**: Local editorial fonts, syntax highlighting, synchronised subtitles, dynamic rhythm, web tour framed by waypoints.

### Horizon 2, medium term: a True Composition Engine
*Goal: go beyond the 13 fixed layouts to allow new compositions.*
- **Scene Graph independent of React**: Declarative tree of nodes (`group`, `text`, `media`, `code`, `chart`, `shape`, `camera`), parent/child hierarchy, constraints, Design Tokens.
- **Independent, frame-based Timeline**: Integer representation in frames (`fps`), visual/audio/subtitle tracks, keyframes, time markers, clear distinction between the duration of an element / animation / scene / project.
- **3-level artistic SDK**:
  1. *High-Level API* (templates, titles, media, transitions, artistic presets).
  2. *Composition API* (groups, constraints, cameras, timelines, nested scenes).
  3. *Primitive API* (shapes, SVG, masks, effects, interpolations, keyframes).
- **Rationalised MCP Gateway & Quality Engine**: Non-blocking asynchronous render, consistent tools, Resources (schemas, presets, components), guided Prompts, automated QA (detection of overflow, orphans, missing media).
- **Rust ↔ Node unification**: `ms-worker-host` drives the Artistique engine (end of the `lavfi` rectangles), with Windows Job Objects, session token and `Host` check; unification of `apps/dashboard` and `portail`.
- **Intelligent Component Registry**: 4 families (*Visual*, *Motion*, *Storytelling*, *Production*), metadata usable by AI, discovery by intent.

### Horizon 3, long term: a Multi-Agent Audiovisual Ecosystem
*Goal: an extensible collaborative platform.*
- **Advanced Audio Storytelling**: Word-by-word time alignment, automatic ducking of the music, SFX triggered on markers.
- **Multi-Agent Architecture**: Specialised agents (*Director*, *Storyboard*, *Design*, *Motion*, *Audio*, *QA*, *Render*) with roles, permissions, history and rollback, while staying 100% usable by **a single generalist agent**.
- **Ecosystem & Measurement**: External plugin system, configurable templates, data-driven variants, **Agent Benchmark** measuring success rate, MCP calls, tokens, render time and visual quality.
- **Distributed render (optional)**: Render Farm only if the volumes exceed one local machine.

---

## 3. Target Architecture (8 Layers) vs Current Reality

| Target Layer | Current State | Relevant Adaptation |
|---|---|---|
| **1. Agent Layer** | Markdown Skills (`skills/`) | Keep loading on demand, add a controlled artistic vocabulary (`cinematic`, `editorial`, `minimal`, `oxide`, etc.). |
| **2. MCP Gateway** | 22 fragmented tools, 1 Resource, 1 Prompt | Merge the duplicates, make the render async, add `validate_mde` / `patch_scene` / `preview_scene`, expose schemas & registry as Resources. |
| **3. Artistique SDK** | `packages/artistique` (1 level, 13 layouts) | Structure it into High-Level (existing layouts preserved), Composition and Primitives. |
| **4. Scene Graph** | Absent (HTML concatenation) | Introduce a JSON/TS model independent of React in `@motion-studio/artistique`. |
| **5. Timeline Engine** | GSAP hardcoded in seconds | Time engine in frames (`fps`), compiled to GSAP/CSS/Canvas. |
| **6. Composition Engine** | 13 fixed layouts | Layouts = high-level templates that can be combined with components & primitives. |
| **7. Rendering Engine** | Dual-Engine Split (Rust `lavfi` vs Node CDP) | Unify under Rust supervision; HTML/GSAP/SVG/Canvas/Three.js adapters (without Remotion). |
| **8. Quality Engine** | Absent | Schema validation + DOM pre-checks (overflow, cut text, media) + preview inspection. |

---

## 4. Evolution MDE v4 → v5 (Additive & Backward Compatible)

MDE v5 extends MDE v4 without breaking the existing files (`$schema: "mde/v4"` stays supported through an automatic normaliser):
- Metadata: `schemaVersion`, `sdkVersion`, `rendererVersion`.
- `tokens`: reusable Design Tokens (colours, local fonts, radii, rhythm).
- `assets`: typed Asset Registry (images, videos, audio, fonts, web captures with actions/waypoints).
- `scenes[].nodes` (optional): free composition by Scene Graph, living alongside `scenes[].layout` (High-Level templates).
- `scenes[].timeline`: markers, keyframes, visual beats synchronised with the voice.
- `scenes[].captions`: structured subtitles.

---

## 5. What must NOT be built now

1. **No Render Farm and no distributed render**: useless as long as the local render is not optimised (Phase 1).
2. **No complex multi-agent orchestration**: premature as long as the MCP Gateway is not asynchronous, validated and reliable for 1 single agent.
3. **No Rust rewrite of the HTML/CSS render engine**: Chromium + Skia are irreplaceable for typographic/Tailwind/SVG rendering; Rust stays the OS/DB/Metrics Control Plane.
4. **No installation of Remotion**: a heavy dependency, redundant with the Artistique/CDP engine that already works.
5. **No external plugin system in Horizon 1**: first stabilise the MDE v5 contract and the internal SDK.
