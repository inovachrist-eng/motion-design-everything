# Forensic Architectural Audit & MDE v7 Evolution (`7.0.0`)

## 1. Summary of the audit on real code
- **Forensic anomalies proven on `entrainement/3/v4.1/storyboard.mde.json` (44 scenes, 779.3 s)**:
  1. **Schema Drift (9 root keys + internal drift)**: `content` (18), `archetypeData` (11), `dialogue` (6), `chart` (2), `data` (1: `v4-11`), `quote` (1), `stats` (1), `timelineRail` (1), `flowDiagram` (1). Internal drift on the 12 `video-overlay-card` scenes (`mode`/`callout` vs `frameMode`/`callouts`).
  2. **Blind cues & ghost targets**: 23/44 scenes targeting an absent `subtitle`, 6/6 `character-stage` targeting `title`/`subtitle` with `trigger`/`attitude`, `v4-40` targeting `bars[0]` on a `line` chart, 8 scenes with a duplicated `reveal`.
  3. **Audio conflict & A/V drift bugs discovered**: empty line `"text": ""` on `v4-26`, 39/44 scenes with constant arithmetic steps, `+5.04s` `xfade` padding bug applied even on `cut` transitions, and `+12.6s` bug on the RMS lip-sync cursor (`rmsCursor += totalFrames`).
  4. **Double identifier `key`/`id` & cache poisoning**: `tl.to('#art-progress', ...)` injected even with `hideFooter: true`, invalidating 100% of the MP4 cache at each scene insertion.
  5. **Static scenes that are too long**: `v4-44` (`kinetic-text`) = 33.6 s, `v4-08`/`v4-32` = 29.6 s.
  6. **Memory on long projects (30–60 min)**: RMS `spawnSync` capped at `64 MB` (`ENOBUFS` on 60 min).

## 2. MDE v7 architecture implemented
- **Strict JSON schemas**: `schemas/tokens-v7.schema.json`, `schemas/vision-v7.schema.json`, `schemas/storyboard-v7.schema.json`.
- **Structured AI diagnostics**: `packages/artistique/src/diagnostics.ts` (`MdeDiagnostic`).
- **Backend capability manifests**: `packages/artistique/src/backends.ts` (`BACKEND_CAPABILITIES`, `checkBackendCapability`).
- **Declarative contracts without arbitrary JS**: `packages/artistique/src/contract-engine.ts` (`ContractExpr`, `evaluateContracts`).
- **Unified registry of components & `targetableSlots`**: `packages/artistique/src/component-manifest.ts` (`queryMdeCapabilities`, `detectRedundantComponent`).
- **Automatic migration `v2..v6 → v7`**: `packages/artistique/src/migrator.ts` & `scripts/mde-migrate.mjs`.
- **Multi-level static validator (6 levels, zero side effects)**: `packages/artistique/src/validator-v7.ts`.
- **Frame-exact `MDE IR` compiler & differential validation**: `packages/artistique/src/ir.ts`.
- **Segmented planner & `--resume` journal**: `packages/artistique/src/planner.ts`.
- **Render & streaming**: `scripts/render-artistique.mjs` (static gate before Playwright, RMS PCM extraction in streaming, `overlapOutFrames = 0` on `cut`, `rmsCursor += nominalFrames`, `document.fonts.ready`, `window.__mdeDisposeScene()`).
- **Real attitude of the characters & duo filtering**: `character-editorial-svg.ts` & `vector-story.ts` (eyebrows `.char-brow-l`/`.char-brow-r`, `cueMatchesSpeaker`).
- **Targeted visual inspection**: `scripts/inspect-dom.mjs` (`SLOT_BOUNDING_BOX_OVERLAP` collisions between `[data-cue-target]` slots).
- **Rust core `ms-mde-core`**: recursive support of `chapters[].sequences[].scenes[]` in `crates/ms-mde-core/src/validator.rs`.
