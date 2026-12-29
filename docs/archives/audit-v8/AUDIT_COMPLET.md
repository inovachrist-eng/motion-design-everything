# MDE v8, Step 1: forensic audit

- Date: 2026-12-26. Base: `main` @ `bcc840f`, **plus 79 uncommitted entries** (the whole v7/v7.1 engine is in this batch).
- Exhibits: `entrainement/3/v4.1`, `v5`, `v6` ("La dette japonaise est-elle magique ?", Is Japan's debt magic?, 771.74 s).
- No engine code was changed.
- Levels of proof: **[R]** reproduced by running, **[M]** measured on the files, **[L]** read in the code, **[I]** inferred.

## 1. Conclusion

1. **v6 is not a drift of the AI: it is the output the validator demanded.** `strictMotionRules` forbids reusing a 2D layout more than 2 times, bans SVG characters and advises `spatial-world` instead. `spatial-world` escapes the ceiling because what is counted there is a free zone name. Submitted to these rules, v5 collects **64 errors**; v6 has **0**. [R]
2. **Rive never worked.** The repository contains no `.riv`, and the runtime would fail on loading even with a valid file (`rive.load()` not awaited). There is nothing to "restore": it is a new piece of work. [R/L]
3. **The central badge of v5 is an animation bug, not a layout bug.** GSAP overwrites the SVG translation of the group. The fix is small, but it touches every SVG element positioned by `transform`. [R]
4. **"Valid" says almost nothing about the picture.** No check looks at what is really displayed in `spatial-world`.
5. **The render foundation deserves to be kept**: deterministic capture, durations computed in frames, cache per scene, A/V drift of 0.03 s.

## 2. Pipeline really executed

```text
storyboard + vision + tokens (JSON)
 → validator-v7.ts (gate)                → resolver.ts (migration, $ref)
 → compiler.ts (1 HTML page per scene)   → Chrome CDP: seekTo(t) + 1 JPEG per frame
 → FFmpeg (1 MP4 per scene)              → batches of 16 scenes, xfade → mux with the master audio
```

**Structural consequence: one scene = one HTML page = one MP4.** Nothing survives from one scene to the other. `sharedKey`, `lifecycle`, `exitMotion` and *magic move* have zero occurrences in `packages/artistique/src`. [M] The v8 *Magic Move* therefore cannot be added on top: a render unit wider than the scene is needed.

### Present in the code, absent from the render

| Module | Announced | Reality |
|---|---|---|
| `ir.ts` | Frame-exact IR | Imported only by `planner.ts`, the index and a test. The renderer recomputes its own frames. |
| `planner.ts` | Segments + `--resume` journal | Never imported by the renderer. |
| `sdk.ts`, `live-patch.ts`, `patch.ts` | Atomic editing | Exported, with no caller in the renderer. |
| `rive-actor.ts` | Real WASM runtime | Never run with a `.riv`. |
| `crates/ms-mde-core` | Core of the engine | A second validator, called only by `validate-mde.mjs`. It is not on the render path. |
| `packages/mde-native` | NAPI bridge | Launches an `.exe` with `spawnSync` and a temporary file. |
| `crates/ms-worker-host` | Render engine | Delegates to `render-artistique.mjs` if the scene asks for it, otherwise produces a flat `lavfi` colour. |

## 3. Compared measurements

| | v5 | v6 |
|---|---|---|
| Scenes | 52 | 15 (average 51 s, max 76 s) |
| Distinct layouts | 17 | **1** |
| Real video | 21.6% of the time | **0%** (12 photo plates, 80.6 s in total) |
| Characters | 16.3% | 0% |
| 3D primitives | — | 118, of which **77 `monolith-tower` (65%)** |
| Text cards | — | 209, of which 196 `glass-dark` |
| Coordinates written by hand | no | yes, 519 KB storyboard |
| Current validator | failure (24 errors, clips missing) | **0 errors**, 15 warnings |

### v6 camera and objects
- 345 waypoints out of 368 have a roll of ±1.6°. The roll reverses at **269 of the 338** occasions (80%). 276 intervals are exactly 2.2 s. [M]
- Lifetime of the 3D objects: median **13.8 s**, 105 out of 118 exceed 10 s, 17 exceed 20 s, maximum 30.6 s. [M]
- Centre of the object out of frame in 18% of the object × time samples (step of 0.25 s). [M]
- Secondary text (*kicker*) under 14 effective px in **54%** of the samples. [M]
- Horizontal overflow estimated on 25 samples out of 2,139, spread over 11 scenes out of 15 (approximate text width). [M]

Pictures: [v6, 345–373 s then 762–768 s](evidence/v6-frames-345s-768s.jpg). Three blue cubes illustrate "Peu critiques" (not very critical), "Pas de syndicats forts" (no strong unions), "Aucune remise en cause" (no questioning), "Le sujet ne fâche pas" (the subject upsets no one).

### Differences from the diagnosis of the brief
- "Objects planted for 20–30 s": true for 17 out of 118. The common case is 10 to 18 s, which is still too long.
- "Monolith in front of the lens": on the extracted pictures, what blocks is mainly a **set pillar that the engine adds on its own** and which does not exist in the storyboard (V6-05). Correcting the storyboard would have changed nothing.
- "Real media of v5": they are cuts from the *Les Échos* video, logo included (MED-01).
- "Synchronisation on the words": checked word for word on the first 30 seconds only (AUD-01).

## 4. Register of the problems

Severity: **P0** blocks v8, **P1** visible defect or reliability, **P2** debt.

### Governance: the origin of v6

| ID | Sev. | File:line | Root cause | Impact | Proposed fix |
|---|---|---|---|---|---|
| GOV-01 | P0 | `packages/artistique/src/validator-v7.ts:1114` | For `spatial-world`, the reuse ceiling counts `zone.kind`, a free string that the engine never reads. v6 has 34 zones and **34 different names**. [M] | Unlimited all-3D, 2D under a ceiling | Count the share of time per register and the real visual signature |
| GOV-02 | P0 | `packages/artistique/src/validator-v7.ts:1216` | Absolute ceiling of 2 uses per layout, whatever the duration | Penalises 6 layouts of v5; untenable over 30–60 min | Rules of proportion and of consecutiveness |
| GOV-03 | P0 | `packages/artistique/src/validator-v7.ts:1130` | A camera waypoint counts as a visual event | One oscillation every 2.2 s satisfies the rule "no frozen shot > 3 s" | Require a change of content or a camera intention |
| GOV-04 | P0 | `packages/artistique/src/validator-v7.ts:1206` | The fix suggested for an SVG character is `spatial-world` | Pushes the agent towards 3D | Suggestions by cognitive function |
| GOV-05 | P1 | `packages/artistique/src/validator-v7.ts:1240` | Clip judged "dirty" by its path (`assets/clips`) or a flag declared by the author; the picture is never looked at | Renaming a folder is enough to pass | Manifest: rights, watermark, content observed |
| GOV-06 | P1 | `packages/artistique/src/validator-v7.ts:884` | The mere presence of `atWord` counts as an anchor; no comparison with the blueprint | 7 v6 cues have `atWord: "pilot"` and pass | Resolve each anchor, otherwise error |
| GOV-07 | P1 | `packages/artistique/src/validator-v7.ts:975` | Geometric checks reserved for `scene.composition` | No spatial check on the layouts of the registry | Bounding boxes taken from the rendered DOM |
| GOV-08 | P2 | `packages/artistique/src/validator-v7.ts:1098` | `forbidUnmotivatedCuts` declared, never evaluated | False guarantee | Implement or remove |

### v6 3D engine

| ID | Sev. | File:line | Root cause | Impact | Proposed fix |
|---|---|---|---|---|---|
| V6-01 | P0 | `packages/artistique/src/component-manifest.ts:557` | A `spatial-world` scene can last 90 s and contain the whole story | Editing unit lost | 3D limited to a short shot |
| V6-02 | P0 | `packages/artistique/src/spatial-world-3d.ts:28` | The author supplies `eye`, `target`, `position` in raw coordinates | Camera and framing written blind | `cameraIntent` resolved by the engine |
| V6-03 | P1 | `packages/artistique/src/spatial-world-3d.ts:928` | At `exitSec + 0.5`, the object stops being drawn: no exit animation | Abrupt disappearance, hence the tendency to prolong the objects | `lifecycle` + `exitMotion` |
| V6-04 | P1 | `packages/artistique/src/spatial-world-3d.ts:1231` | The reframing uses the **unscaled** width, then applies `scale` (up to 3.5) | Text cut off ("Démograp…") | Reframe after scaling, cap the scale |
| V6-05 | P1 | `packages/artistique/src/spatial-world-3d.ts:731` | 32 pillars placed by noise around the *target*, without taking the eye into account | Pillar in front of the lens | Remove |
| V6-06 | P1 | `packages/artistique/src/spatial-world-3d.ts:927` | Volumes without axis, scale or value; no occlusion test | Mute 3D in place of the charts | Forbid as a substitute for data |

### v5 2D engine and editing

| ID | Sev. | File:line | Root cause | Impact | Proposed fix |
|---|---|---|---|---|---|
| V5-01 | P0 | `packages/artistique/src/compiler.ts:957` | A `reveal` cue applies `y: 20 → 0` to a `<g transform="translate(690,260)">`: the vertical translation is erased. [R] | Badge thrown onto the top label and cut off ([proof](evidence/v5-closed-circuit-reveal-vs-focus.png): `reveal` on the left, `focus` on the right) | Animate an inner group, never the positioned group |
| V5-02 | P1 | `packages/artistique/src/metaphor-diagram.ts:80` | Top and bottom labels computed at y ≈ 0 and 520 in a `viewBox` of 520, container in `overflow-hidden`. [R] | "Report" and "Gel" cut off, even without V5-01 | Reserve room for the labels |
| V5-03 | P1 | `packages/artistique/src/vector-story.ts:526` | In a loop, the clip only starts again after `durée + 4 s` | Up to 4 s of frozen picture, then a jump | Real loop, or forbid the overrun |
| V5-04 | P1 | `scripts/slice-broll.mjs` | The 12 clips start at `trimStart: 0` and may contain the next shot | "Sony · 1989" shows a camcorder, then a face in a studio | Cutting on shot changes + description of the content |
| V5-05 | P0 | `packages/artistique/src/compiler.ts:754` | One HTML page per scene; only transitions: `xfade` and cuts (22 `dissolve`, 22 `cut` out of 52) | Slideshow effect | Continuous stage per sequence |
| V5-06 | P1 | `packages/artistique/src/vector-story.ts:296` | SVG characters animated by a few procedural rotations | Stiffness | Rive, subject to RIV-04 |

### Rive

| ID | Sev. | File:line | Root cause | Impact | Proposed fix |
|---|---|---|---|---|---|
| RIV-01 | P0 | `packages/artistique/src/rive-actor.ts:109` | `rive.load()` returns a `Promise` (v2.61.0 installed) and is not awaited | Initialisation fails, the error is swallowed (`:127`), the canvas stays empty | `await`, and blocking failure |
| RIV-02 | P1 | `packages/artistique/src/rive-actor.ts:145` | `StateMachineInstance.reset()` does not exist in the API | Non-deterministic going back | Recreate the instance and replay |
| RIV-03 | P1 | `packages/artistique/src/rive-actor.ts:92` | `File` is released by `unref()`, not `delete()` | WASM leak | Tested release sequence |
| RIV-04 | **P0** | — | **No `.riv` in the repository.** [M] A rig is built in the Rive editor; the current chain cannot produce one. | Pillar 3 has no raw material | Decision to take before step 2 (§ 6) |
| RIV-05 | P1 | `packages/artistique/src/rive-actor.ts:147` | Only `mouthOpen` and `isTalking` are driven; viseme, pose and expression are computed in a test function | No acting | Contract of inputs read from the `.riv` |

### Render and holding under load

| ID | Sev. | File:line | Root cause | Impact | Proposed fix |
|---|---|---|---|---|---|
| REN-01 | P0 | `scripts/render-artistique.mjs:312` | Cache purge at **400 MB on startup**, before the adaptive ceiling is computed (`:353`) | Resuming a long interrupted render destroys scenes already rendered | Purge after resolution, never the scenes of the project |
| REN-02 | P1 | `scripts/render-artistique.mjs:767` | `--resume` shows a message; no code writes the journal | Resuming limited to the cache | Plug in a real journal |
| REN-03 | P1 | `scripts/render-artistique.mjs:1458` | If `xfade` fails, fallback concatenation without alert or check of the result | Possible drift, invisible | Blocking failure |
| REN-04 | P2 | `scripts/render-artistique.mjs:88` | `vbatch-*` excluded from the purge | 1.1 GB accumulated (total cache 2.6 GB) | Include |
| REN-05 | P1 | `scripts/render-artistique.mjs:1060` | One JPEG capture per frame; the scene is the cache unit | Changing one v6 word redoes up to 76 s | Short segments |
| REN-06 | P2 | `packages/artistique/src/compiler.ts:749` | Fonts loaded from Google Fonts | Render dependent on the network | Local fonts |

Speed: at most 41 min for 12 min 51 s, from the dates of the v6 files, which is about 3.2 times the duration. **[I]** At this pace, 60 min would take more than 3 h. Machine noted in `checklist.md`: 2 cores, 7.9 GB of RAM.

### Audio, media, quality

| ID | Sev. | File | Root cause | Impact | Proposed fix |
|---|---|---|---|---|---|
| AUD-01 | P0 | `entrainement/3/v6/audio-blueprint.words.json` | 217 entries, "word-level" over 0–30 s, sentence anchors placed by hand afterwards | *Beat* on the word impossible | Automatic forced alignment |
| MED-01 | P0 | `entrainement/3/v5/storyboard.mde.json` | Clips extracted from the *Les Échos* video (visible logo), then deleted from the disk | **v5 can no longer be rendered**; rights problem if distributed | Bank of media under a clear licence |
| MED-02 | P1 | `entrainement/3/v5/storyboard.mde.json` | Real people named, drawn and quoted | Editorial risk | Check each quotation by ear, or a fictitious narrator |
| QA-01 | P1 | `scripts/audit-mp4.mjs:157` | The audit looks for streams, volume, silences and freezes > 6.5 s, nothing else | v6 gets `issues: []` | Separate picture QA |
| QA-02 | P1 | `packages/artistique/src/__tests__/v71-spatial-world-3d.test.ts:49` | Tests on the presence of HTML strings and on the maths | V5-01 and V6-04 invisible | Tests on reference pictures |
| QA-03 | P2 | `packages/artistique/src/__tests__/v7-oxide-hybrid.test.ts:106` | Latency assertion < 5 ms | Fails on a busy machine | Take it out of the unit test |
| QA-04 | P2 | `scripts/build-motion-docs.mjs:14` | Does not import `spatial-world-3d.ts` | Catalogue with 29 layouts without `spatial-world`, while `docs:check` answers `clean` | Import the index |
| RUST-01 | P2 | `crates/ms-mde-core/src/validator.rs` | The "−98%" compares two different jobs: the TypeScript also probes disk and media | Announced gain not demonstrated, duplicated rules | A single validator is authoritative |
| GIT-01 | P1 | repository | v7/v7.1 engine not committed; `entrainement/` ignored by Git | Possible loss, no way back | Commit before lot 0 |

## 5. State of the tests

| Suite | Result |
|---|---|
| Vitest (`packages`, `apps/mcp-server`), 2 halves in parallel | **123 / 124**. The failure is QA-03 (33.9 ms against 5 ms); run again alone, the file passes 5 / 5. |
| `cargo test -p ms-mde-core` | 2 / 2, no test on `timeline.rs` nor `validator.rs` themselves |
| `npm run docs:check` | `clean`, wrongly (QA-04) |

Not done: other Rust crates, portal, dashboard, RAM measurement, complete render, full viewing of the two films (contact sheets and extracted pictures only).

## 6. Keep / Refactor / Replace / Remove

| Keep | Refactor |
|---|---|
| `seekTo(t)` + CDP capture | `validator-v7.ts`: keep structure and diagnostics, replace the movement rules |
| Computation in frames, `overlapOutFrames` | `compiler.ts`: from the scene to the sequence |
| Resolution and tokens in 3 files | `render-artistique.mjs` (1,724 lines): split |
| Editorial and data 2D layouts | `metaphor-diagram.ts`, `vector-story.ts`: V5-01 to V5-04 |
| Format `chapters → sequences → scenes`, `content` | `ir.ts`: make it the only source of the render |
| `physics.ts`, French typography, contrast | `scene-graph.ts`, `camera.ts`: possible base of the 2.5D stage |
| Migrator v2–v6 → v7 | `resolve-clean-media.mjs`: add rights and content |

| Replace | Remove |
|---|---|
| `rive-actor.ts` | Current `strictMotionRules` |
| `character-editorial-svg.ts`, once a rig is validated | Set pillars, camera oscillation |
| `spatial-world` as a scene → short 3D shot | `apps/render-worker` and `scene-library`, after checking the uses |
| Duplicated TS/Rust validators → a single one | Inherited skills (see `SKILLS_AUDIT.md`) |

## 7. Decisions awaited before step 2

1. **Rive**: who supplies the master rig `.riv`? Without an answer, v8 must plan for a "characters" register that is empty at the start.
2. **Media**: what authorised source replaces the *Les Échos* extracts? The goal of 20–30% depends on it.
3. **Rust**: no measured bottleneck justifies it, the time goes into picture capture. To be considered only if the core becomes the single validator and compiler.
