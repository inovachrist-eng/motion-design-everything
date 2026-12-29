# Plan for Improving Transitions: Motion Studio

> Goal: Move from generic and costly FFmpeg `xfade` transitions to a **3-level system of cinematic transitions**, fast on a modest CPU (2 cores / 8 GB RAM) and synchronised with the audio.

---

## 1. Diagnosis of what exists

- **What exists**: 7 FFmpeg `xfade` transitions (`dissolve`, `fadeblack`, `smoothleft`, `smoothright`, `wipeleft`, `circleopen`, `zoomin`) + `acrossfade` in `scripts/render-artistique.mjs`.
- **Limits identified**:
  1. **Needless CPU/RAM cost**: `mergeBatchWithXfade` re-encodes 6 complete scenes in full (e.g. 6 × 18 s = 108 s) although the transitions last only `0.4s` each!
  2. **Generic render**: no directional motion blur, no `whip-pan`, no `zoom-punch`, no `luma-matte` / `film-burn`, no `split-curtain`.
  3. **Zero transitions inside a scene**: no transition between 2 visual states within the same scene (apart from the cross-fade of `sequence` backgrounds added in Session 4).
  4. **Zero Match-Cut**: an element present in scene N and N+1 cannot morph smoothly.
  5. **Basic audio sync**: SFX played at the start of the scene without a pre-riser (`-0.25s`) or exact timing on the cut frame.

---

## 2. Target Architecture of the Transitions (3 Levels)

### Level 1: Intra-Scene & Camera Transitions (DOM / Timeline)
- **Real-time background cross-fade** (`background.type = "sequence"`, already implemented in `backgrounds.ts`).
- **CSS masks & wipes (`clip-path`)**: `iris-reveal`, `curtain-horizontal`, `diagonal-wipe` driven by `TimelineTrack` (0 extra FFmpeg cost).
- **Camera transitions**: `whip-pan`, `dolly-zoom`, `focus-rack` on the `CameraRig` (Step 3).
- **Match-Cut (`sharedElementId`)**: automatic interpolation of the position/scale/opacity of an element shared between two moments or two scenes.

### Level 2: Cinematic Inter-Scene Transitions & Surgical Encoding (FFmpeg)
- **Major optimisation: surgical re-encoding (Segment-Only `xfade`)**:
  - For each cut between Scene A (`durA`) and Scene B (`durB`) with transition `trDur` (e.g. `0.5s`):
    - Copy **without re-encoding** (`-c copy`) `[0 .. durA - trDur]` of A.
    - Re-encode **only the window of `2 × trDur` (~1 s)** around the cut with `xfade` + `acrossfade`.
    - Copy **without re-encoding** (`-c copy`) `[trDur .. durB]` of B.
  - **Expected gain**: **4× to 6× faster** on 2 cores, RAM divided by 3, zero quality loss on 95% of the video.
- **Library of cinematic presets**:
  - `whip-pan-left` / `whip-pan-right` (fast slide + directional blur `avgblur` for 0.3 s).
  - `zoom-punch` (dynamic zoom-in + subtle flash).
  - `film-burn` / `luma-matte` (transition through a luminance mask).
  - `split-curtain` (horizontal or vertical opening from the centre).
  - `glitch-cut` (fast 0.25 s tech cut for code/Oxide scenes).

### Level 3: Audiovisual Synchronisation of the Transitions
- **Pre-riser (`-0.25s` before the cut)**: gentle rise in sound that prepares the viewer.
- **Exact Impact / Whoosh (`0.00s` on the cut frame)**: aligned with the exact offset of the transition.
- **Ducking envelope**: the music breathes briefly on the transition, then goes down again as soon as the voice resumes (`+0.35s`).

---

## 3. Implementation Roadmap (4 Stages)

| Stage | Content | Files | Acceptance criterion |
|---|---|---|---|
| **T1** | **Surgical encoding (Segment-Only `xfade`)**: re-encode only the transition windows. | `scripts/render-artistique.mjs` | Merge time reduced ≥4× on an 8-scene documentary; zero A/V drift. |
| **T2** | **Cinematic presets**: `whip-pan`, `zoom-punch`, `split-curtain`, `glitch-cut`, `luma-matte`. | `scripts/render-artistique.mjs`, `packages/shared-schemas/src/index.ts` | All the presets validated by Zod and tested in a `draft` render. |
| **T3** | **Transition SFX sync**: pre-riser `-0.25s` + impact at `0.00s` + clean audio envelope. | `scripts/render-artistique.mjs` | Zero collision between transition SFX and the start of the narration. |
| **T4** | **Intra-scene transitions & Match-Cut**: `clip-path` wipes + `sharedElementId` in `scene-graph.ts`. | `packages/artistique/src/{scene-graph,timeline}.ts` | Smooth transition between 2 states in the same scene without a cut. |
