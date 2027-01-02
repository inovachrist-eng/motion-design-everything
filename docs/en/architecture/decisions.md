# Architectural Decisions (ADR): Motion Studio

> Journal of the structuring decisions that came out of the audit of 2026-12-25.

---

## ADR-001: Gradual unification of the Dual-Engine without a total rewrite

- **Problem identified**: The repository contains two disconnected engines: the Rust Control Plane (`crates/*`), whose renderer only generates plain `lavfi` rectangles, and the Artistique engine (`packages/artistique` + `scripts/render-artistique.mjs`), which produces the real videos but outside the control of Rust/DB/UI.
- **Options considered**:
  1. Remove the Rust backend and move everything to Node.js.
  2. Rewrite the HTML/video render engine in Rust.
  3. Keep the two complementary roles and reconnect them gradually (Phase 1 on Artistique, Phase 4 supervision by `ms-worker-host`).
- **Solution chosen**: **Option 3**.
- **Reasoning**: The Rust backend (SQLite, metrics, analyzer, security, Windows tray) is already clean and working; the Artistique engine already produces real videos. Reconnecting them avoids a costly rewrite.
- **Consequences**: Immediate improvements in Phase 1/2 without being blocked on Rust; clean unification in Phase 4.
- **Alternatives rejected**: Complete rewrite (too risky); abandoning Rust (loss of the metrics, DB, analyzer and OS supervision).

---

## ADR-002: Render architecture sparing with CPU/RAM (Adaptive to the host)

- **Problem identified**: On an `Intel i5-7300U` host (2 cores / 4 threads, 7.9 GB RAM), `--concurrency 3` starts 3 Chromes + 3 FFmpegs (~18 x264 threads) + a per-frame SVG `<feTurbulence>`, causing CPU/RAM saturation and a strong slowdown of the PC, plus 898 MB of unpurged cache.
- **Options considered**:
  1. Let the user pass `--concurrency 1` manually.
  2. Make the engine adapt itself to the resources (`os.availableParallelism()`, `os.freemem()`), cap FFmpeg `-threads`, lower the priority of the child processes, remove the per-frame `<feTurbulence>`, add a `draft` profile and an LRU purge of the cache.
- **Solution chosen**: **Option 2**.
- **Reasoning**: An AI agent or a user should not have to guess the CPU/RAM flags in order not to freeze their machine.
- **Consequences**: Smooth builds on modest machines, measurable speed gains on per-frame rasterisation, disk under control.
- **Alternatives rejected**: Option 1 (fragile, bad UX for agents and humans).

---

## ADR-003: MDE v4 → v5 evolution, additive and backward compatible

- **Problem identified**: The `.mde.json` v4 format can be read by LLMs but lacks strict validation (`packages/shared-schemas` = 1 line), partial patch, structured Design Tokens and free composition.
- **Options considered**:
  1. Break v4 and invent a new format from scratch.
  2. Evolve v4 additively towards v5 with a strict Zod schema in `packages/shared-schemas` and an automatic v4→v5 normaliser.
- **Solution chosen**: **Option 2**.
- **Reasoning**: Preserves all the existing projects (`tailwind-doc.mde.json`) while opening the way to the Scene Graph, the Timeline and actionable validations.
- **Consequences**: Migration without friction; errors detected before any launch of Chrome/FFmpeg.
- **Alternatives rejected**: Breaking redesign (immediate migration debt).

---

## ADR-004: Scene Graph independent of React & abandoning the ghost dependency Remotion

- **Problem identified**: `packages/scene-library` and `docs/ARCHITECTURE.md` reference Remotion although it is not installed, while `compiler.ts` couples the data directly to fixed HTML/GSAP strings.
- **Options considered**:
  1. Install and integrate Remotion everywhere.
  2. Build a declarative Scene Graph independent of React + frame-based Timeline, compiled to light adapters (HTML/Tailwind/GSAP, SVG, Canvas, WebGL/Three.js).
- **Solution chosen**: **Option 2**.
- **Reasoning**: Avoids lock-in to Remotion (licence, weight, React complexity) and matches directly the vision of a declarative multi-adapter engine.
- **Consequences**: Portable scene model, testable without a browser, compatible with future 2D and 3D renders.
- **Alternatives rejected**: Remotion (heavy dependency never really used in the repository).

---

## ADR-005: Rationalisation of the MCP Gateway & security hardening (SSRF)

- **Problem identified**: `apps/mcp-server` exposes 22 tools including duplicates (`render_artistique_video` / `render_mde_project`), hardcoded Windows paths (`D:/CODAGE/...`), a 15 min blocking render, no partial patch tool; `capture-web.mjs` has no SSRF protection.
- **Options considered**:
  1. Continue to pile up ad hoc MCP tools.
  2. Rationalise around consistent, asynchronous and composable tools (`validate_mde`, `patch_scene`, `preview_scene`, `render_video`), enrich Resources/Prompts and secure `capture-web.mjs` (blocking private/loopback/metadata IPs and redirects).
- **Solution chosen**: **Option 2**.
- **Reasoning**: Reduces the LLM context, removes blocking timeouts and closes a critical security flaw (SSRF).
- **Consequences**: Better success rate for AI agents, network security under control, portability across machines.
- **Alternatives rejected**: Status quo (unacceptable MCP debt and security risk).

---

## ADR-006: Art direction for `tailwind-documentary` v2 (leaving "slideware" behind)

- **Problem identified**: Inspection of the previews (`scene-01.png`, `scene-04.png`, `scene-15.png`, `scene-18.png`) shows repetitive 24 s slides, a `Segoe UI` font, orphan punctuation (`?`), badly framed web scroll, code without syntax highlighting and zero subtitles.
- **Options considered**:
  1. Adjust only a few colours in `tailwind-doc.mde.json`.
  2. Improve the Artistique compiler structurally (local fonts, `text-wrap: balance`, syntax highlighting, synchronised subtitles, web scroll waypoints, visual rhythm), then produce `tailwind-documentary` v2 as the reference showcase.
- **Solution chosen**: **Option 2**.
- **Reasoning**: Correcting the engine benefits all the future videos generated by the agents, not only this documentary.
- **Consequences**: Immediate and measurable leap in quality from Phase 2.
- **Alternatives rejected**: Local cosmetic touch-up (does not solve the structural problem).

---

## ADR-007: Audio / Voice / Scene synchronisation driven by TTS timestamps & a frame-exact timeline

- **Problem identified**: Sound/voice/scene synchronisation is bad: `minDuration: 24..26` creates 5 to 8 s of dead silence per scene, `tts-local.mjs` throws away the `WordBoundary`/`SentenceBoundary` timestamps of `msedge-tts` (everything is shown in 1.2 s), SFX at `t=0` collide with `acrossfade` and the voice, the GSAP exit overlaps `xfade`, and the `xfade`/`acrossfade` batches accumulate AAC drift.
- **Options considered**:
  1. Adjust `minDuration` manually in each `.mde.json`.
  2. Build a real audiovisual synchronisation engine from Phase 2: capture of the `WordBoundary`/`SentenceBoundary` timestamps in `tts-local.mjs`, scene duration driven by the real voice + calibrated breathing space (`0.4–0.6s`), visual beats & subtitles synchronised with the timestamps, muxing without drift (`aresample=async=1:first_pts=0`, offsets aligned to exact frames), removal of the double GSAP/xfade fade, music ducking (`sidechaincompress`) and SFX properly timed.
- **Solution chosen**: **Option 2** (promoted to **Phase 2 / `P2-03bis`**, direct prerequisite of `tailwind-documentary` v2).
- **Reasoning**: A video with bad voice/picture sync remains amateurish even with beautiful graphics. The timestamps are already available for free in `msedge-tts`.
- **Consequences**: Natural narrative rhythm, zero unintended dead silence, visual reveals timed to the voice, exact subtitles and zero A/V drift.
- **Alternatives rejected**: Option 1 (fragile manual adjustment without sync inside a scene).


---

## ADR-008: Unification of the business payload under `scene.content` and of the identifier under `key` in `mde/v7` (`7.0.0`)

- **Problem identified**: The forensic audit of `entrainement/3/v4.1/storyboard.mde.json` (44 scenes) reveals 9 competing root payload keys (`content`, `data`, `archetypeData`, `chart`, `flowDiagram`, `timelineRail`, `stats`, `quote`, `dialogue`), an internal divergence on `video-overlay-card` (`mode`/`callout` vs `frameMode`/`callouts`), and a double identifier (`key` vs `id`).
- **Solution chosen**: In strict `mde/v7` (`schemas/storyboard-v7.schema.json`), `key` is the only canonical identifier (`id` forbidden) and `content` is the only business payload key (or `composition` for the free Scene Graph). Automatic migration handled by `scripts/mde-migrate.mjs --to v7`.
- **Alternatives rejected**: Creating a 10th key (`payload`) or tolerating `data` + `content` in parallel in the strict validator.

---

## ADR-009: Introduction of `MDE IR` (`MdeIrProject`) between static validation and backends

- **Problem identified**: The mutating hydration `hydrateV6ToRuntime` caused duplicated time computations (A/V drift of `+5.04s` on `cut` transitions and `+12.6s` on the RMS lip-sync cursor) and 100% invalidation of the MP4 cache through `sceneIndex`/`totalScenes`.
- **Solution chosen**: `packages/artistique/src/ir.ts` produces an immutable `MdeIrProject` with flattened tokens, frame-exact computation (`overlapOutFrames === 0` on `cut`), `rmsSlice` splitting aligned with `timelineStartFrame`, `depGraph` and pure `cacheHash`.

---

## ADR-010: Declarative registry of `targetableSlots` and state machine (FSM) of the cues

- **Problem identified**: On `v4.1`, 23/44 scenes targeted a non-existent `"subtitle"`, 6/6 `character-stage` scenes sent `trigger`/`attitude` to `title`/`subtitle`, `v4-40` targeted `bars[0]` on a `line` chart, and 8 scenes duplicated `reveal`.
- **Solution chosen**: `packages/artistique/src/component-manifest.ts` declares for each component its `targetableSlots`, its `SUPPORTED_ACTIONS_BY_SLOT_KIND` matrix, its duration bounds (`durationBounds`) and its `costProfile`. The validator tracks the state `{ hidden, visible }` per slot.

---

## ADR-011: Single static validation pipeline with 6 levels (zero side effects before the render)

- **Problem identified**: `render-artistique.mjs` called `resolveMdeProject()` (Playwright captures) before `validateMdeStrict()`, while `validate-mde.mjs` loaded neither `visionRef` nor `tokensRef`.
- **Solution chosen**: `validateMdeProjectMultilevel()` (`packages/artistique/src/validator-v7.ts`) runs the 6 levels in a pure way (Syntax, Semantics/Slots, Time/Audio, Geometry, Resources, Capabilities/Contracts) before any web capture or Chrome/FFmpeg render, emitting structured `MdeDiagnostic` objects.

---

## ADR-012: Contracts through closed typed JSON expressions (`ContractExpr`), zero arbitrary JS

- **Solution chosen**: `packages/artistique/src/contract-engine.ts` evaluates a closed JSON AST (`exists`, `eq`, `gt`, `contrastGte`, `implies`, `and`, `or`, `not`, etc.) without `eval()` or `new Function()`.

---

## ADR-013: TypeScript consolidation first, Rust `ms-mde-core` targeted at validated hot paths

- **Solution chosen**: All the v7 semantic rules, `MDE IR` and manifests are consolidated in pure TypeScript (~13 ms for 44 scenes). RMS PCM audio processing moves to **chunked streaming** (fixing the `64 MB` crash on 60 min). `crates/ms-mde-core` is updated to read hierarchical `chapters[]` and stays ready for a later NAPI-RS extension.
