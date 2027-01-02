# Central Architecture: MDE v5 (Agent-First Audiovisual Composition Engine)

> Central reference documentation describing the actual, verified architecture of MDE v5.

---

## 1. Overall Architecture of MDE

MDE v5 unifies declarative creation through **High-Level templates** (historical layouts compatible with v4/v5) and **free composition** through **Scene Graph + independent Timeline**:

```
AI Agent (MCP Gateway)
  ├── discover_components / get_component_spec  → @motion-studio/component-registry
  ├── validate_mde (Zod + QA levels A/B/C)      → @motion-studio/shared-schemas + qa.ts
  ├── project_write (film.mdsl, edits in text)  → crates/ms-mde-lang (compiles film.mdsl into film.json)
  └── preview_mde_scenes / render_mde_project   → scripts/render-artistique.mjs (Chrome CDP + FFmpeg)

Since 0.7.0, the tools that edited film.json (`patch_mde_scene`, `patch_mde_element`, `update_mde_timeline`, `apply_patch`, `rollback_mde_revision`, `refine_mde_scene`, `autofix_mde`, `upsert_chapter`, `migrate_mde_v5_to_v6`) are removed: an AI writes film.mdsl with `project_write`, in English only since 0.7.2.
```

---

## 2. Honest Audit Matrix (4 statuses)

| Capability | Actual status | Proof / File |
|---|---|---|
| MDE v4/v5 Zod schema + normalisation | **Implemented and tested** | `packages/shared-schemas/src/index.ts`, `schemas.test.ts` |
| Free Scene Graph (`composition.elements`, nesting, element patch) | **Implemented and tested** | `packages/artistique/src/scene-graph.ts`, `engine-v5.test.ts` |
| Translation of historical layouts → Scene Graph (`layoutToSceneGraph`) | **Implemented and tested** | `packages/artistique/src/scene-graph.ts` |
| Independent Timeline & deterministic evaluation (`evaluateTimelineAt`) | **Implemented and tested** | `packages/artistique/src/timeline.ts`, `engine-v5.test.ts` |
| Intelligent Component Registry + dynamic registration | **Implemented and tested** | `packages/component-registry/src/registry.ts`, `registry.test.ts` |
| Audio sync (`audio.segments[].events[]` + `timingSource: measured/estimated`) | **Implemented and tested** | `packages/artistique/src/timeline.ts`, `scripts/tts-local.mjs` |
| Validation A (Structural), B (Temporal), C (Static visual bounds) | **Implemented and tested** | `packages/artistique/src/qa.ts`, `engine-v5.test.ts` |
| Advanced validation C (real-time Chromium DOM inspection / contrast) | **Absent** | Planned for the next phase (CDP `preview-only` extension). |
| Validation D (render telemetry per scene / memory leak detection) | **Partly implemented** | Overall metrics in `crates/ms-metrics`, not yet per CDP scene. |
| Rust `ms-worker-host` ↔ Artistique unification (end of `lavfi`) | **Declared but not operational** | `crates/ms-worker-host/src/lib.rs` (Phase 4). |

---

## 3. Scene Graph Model (`packages/artistique/src/scene-graph.ts`)

- Each scene can define `composition: { width, height, background, elements: SceneNode[] }`.
- Supported node types: `group`, `shape`, `text`, `image`, `video`, `code`, `chart`, `browser`, `badge`, `card`, `caption`.
- Each node has: `id`, `type`, `visible`, `content`, `source`, `transform` (`x`, `y`, `width`, `height`, `scale`, `rotate`, `rotateX`, `rotateY`, `opacity`, `zIndex`), `style`, `props`, `children` (recursive nesting).
- `patchSceneElement(spec, sceneId, elementId, patch)` changes a single element without rebuilding the scene.
- `layoutToSceneGraph(scene, dims)` converts any historical layout into a `SceneComposition`.

---

## 4. Time Model (`packages/artistique/src/timeline.ts`)

- `TimelineSpec`: `{ duration, fps, tracks: TimelineTrack[], markers?: TimelineMarker[] }`.
- Properties that can be animated: `opacity`, `x`, `y`, `scale`, `rotate`, `rotateX`, `rotateY`, `widthPct`.
- Easings: `linear`, `easeIn`, `easeOut`, `easeInOut`, `backOut`.
- `evaluateTimelineAt(timeline, timeSec)` is **100% deterministic** (no dependency on previous frames) and shares the same mathematical logic as the browser runtime `window.seekTo(t)`.
- Editing: `moveTrack(timeline, target, deltaSec)` and `upsertKeyframe(timeline, target, property, keyframe)`.

---

## 5. Component Registry (`packages/component-registry/src/registry.ts`)

- Exposes `listComponents()`, `getComponent(id)`, `searchComponentsByIntent(query, capability?)`, `validateComponentConfig(id, config)` and `registerComponent(descriptor)`.
- Native components registered: `text`, `shape`, `code`, `chart`, `browser-tour`, `caption-bar`.
- Extensible without changing the core of the engine through `registerComponent()`.

---

## 6. Audiovisual System

- `scripts/tts-local.mjs` captures the `WordBoundary` / `SentenceBoundary` events of `msedge-tts` and states explicitly `timingSource: "measured" | "estimated"`.
- `scene.audio.segments[].events[]` (`animate-in`, `animate-out`, `highlight`, `set`) are compiled into `TimelineTrack[]` through `compileAudioEventsToTracks()`.
- `scripts/render-artistique.mjs` applies `syncMode: "voice"`, exact alignment to the frame, `aresample=async=1:first_pts=0` and `sidechaincompress` music ducking.

---

## 7. Validation System (`packages/artistique/src/qa.ts`)

- **Level A (Structural)**: strict Zod schema (`validateMdeSpec`), unique IDs, `web.*`/`assets.*`/`data.*` references, existence of local files.
- **Level B (Temporal)**: track targets present in `composition.elements`, keyframes within `[0, duration]`, audio segments `end > start`, risk of dead silence (`DEAD_SILENCE_RISK`).
- **Level C (Visual bounds)**: static detection of out-of-frame elements (`ELEMENT_OUT_OF_FRAME`) with a direct suggestion of a `patch_mde_element` call.

---

## 8. SDK Interfaces & MCP Tools

- **SDK (`@motion-studio/artistique`)**: `compileSceneHtml`, `compileCompositionHtml`, `layoutToSceneGraph`, `evaluateTimelineAt`, `moveTrack`, `upsertKeyframe`, `compileAudioEventsToTracks`, `patchMdeScene`, `patchSceneElement`, `runStaticQa`, `resolveMdeProject`.
- **MCP (`apps/mcp-server`)**: `discover_components`, `get_component_spec`, `validate_mde`, `project_write` (film.mdsl), `preview_mde_scenes`, `render_mde_project` (async), `get_mde_render_status`, `cancel_mde_render`, plus Resources `motion://registry/components` and `motion://capabilities/artistique`.

---

## 9. Compatibility Rules & Roadmap

- **Backward compatibility guaranteed**: all MDE v4 files (`tailwind-doc.mde.json`) and layout-based MDE v5 files (`tailwind-doc-v2.mde.json`) stay 100% valid and renderable.
- **Next steps**:
  1. Rust `ms-worker-host` ↔ Artistique unification (Phase 4).
  2. Real-time DOM inspection in Chromium (contrast, computed bounding boxes) for advanced Level C.
  3. Reproducible benchmarks on 5 types of videos.
