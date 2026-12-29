# Implementation Plan: MDE v7.1 "True 3D Spatial World" & Pilot `entrainement/3/v6` (30 s)

This document records the architecture and implementation plan of **MDE v7.1**, which aims to replace static 2D slides and stiff animations with a **real 3D spatial engine: WebGL1 + unified 4×4 perspective projection + 6-DOF spline camera + word-by-word audio reactivity**.

## Architecture of the v7.1 Pipeline

```text
Master audio + Words[] (exact timestamps)
  → Purge & Resolver of clean assets (scripts/resolve-clean-media.mjs)
  → Storyboard v7.1 (strictMotionRules)
  → Static Validator Gate 0 (0 hold > 3s, 0 linear, 0 SVG stiff, 0 polluted clip)
  → 3D Spatial Engine (packages/artistique/src/spatial-world-3d.ts)
      ├── Volumetric 3D WebGL1 (monuments, beam scale, G7 ribbon, 3D spectrum, waves, OKLab fog, 420 bokeh)
      └── Vector HUD projected in 4×4 (photo plates with DOF, kinetic type, leader lines)
  → 1080p 24fps render + Multi-moment inspection + MP4 audit --deep
```

## Key work areas
1. **Universal typographic hygiene**: `packages/artistique/src/typography.ts` (`escHtml`, `formatFrenchTypography`).
2. **Eradicating flicker**: `compiler.ts` (CSS lock `transition: none !important`, removal of the 44% cap, `tl.fromTo` flash fix, removal of the double `scale` on text DOM), `physics.ts`, `vector-story.ts`, `diagrams.ts`, `render-artistique.mjs` (`V_BATCH_SIZE = 16`, waiting for `window.__mdeRiveReady`).
3. **Real Rive WASM runtime**: `packages/artistique/src/rive-actor.ts` (asynchronous loading of `/rive/canvas_advanced.mjs`, `sm.advance(dt)` + `artboard.advance(dt)`, `renderer.align(...)`).
4. **Continuous 3D spatial engine**: `packages/artistique/src/spatial-world-3d.ts` (registered in `layout-registry.ts`, `component-manifest.ts`, `index.ts`).
5. **Blocking governance**: `strictMotionRules` in `types.ts` and `validator-v7.ts`, redesign of the 3 MDE skills.
6. **Purge of the old assets & pilot `entrainement/3/v6` (30 s)**: removal of `assets/clips`, `assets/clips-v2`, `clips.json`, `clips-full.json`; download of high-resolution Wikimedia assets into `entrainement/3/v6/assets/`; render and audit of `dette-japonaise-v6-pilot-30s.mp4`.

## Roadmap towards the full-length `v6` (12 min 51 s)
1. Validate the **30 s** pilot visually (`00:00 → 00:30`).
2. Extend the resolver of clean assets and the word-by-word transcription to `full-reference.wav` (`771.74 s`).
3. Build 5 distinct `spatial-world` chapters (1 3D world per act + motivated transitions) that respect `strictMotionRules`.
4. Render and audit each chapter independently, then assemble the final 1080p 24 fps master.
