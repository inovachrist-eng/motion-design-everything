---
name: motion-qa-auditor
description: Mandatory pre-delivery visual and technical QA audit checklist for Motion Studio renders. Prevents regressions in pacing, code overflow, icon framing, subtitles, and A/V sync.
---

# Motion QA Auditor

Run this checklist before declaring ANY video render complete.

## 1. Automated Blocking QA (`scripts/validate-mde.mjs` + `runStaticQa`)
- `DUPLICATE_SCENE_TITLE` & `DUPLICATE_VOICEOVER`: **0 duplicates allowed** (blocking error).
- `META_PROMPT_LEAK`: **0 leaked prompt/skill strings** allowed (blocking error).
- `OFF_TOKEN_COLOR`: **0 electric blues** (`#2563EB`, `#38BDF8`, `#60A5FA`, `#3B82F6`) in editorial scenes (blocking error).
- `LONG_SCENE_MISSING_CUES`: every scene `> 8s` (non-exempt) MUST have `>= 2` timed `cues[]` (blocking error).
- `MISSING_LAYOUT_PAYLOAD`: required payload fields must exist for every layout (blocking error).
- `TOO_MANY_STATIC_KPI_SCENES`: `stats` + `features` must be <= 40% of scenes.
- `CODE_LINE_TOO_LONG`: flag any code line `> 78` chars unless `CodeSurface` auto-wrap/auto-fit is active.

## 2. Visual Frame Inspection (MANDATORY)
Inspect at least **6 diverse preview PNGs** via `read_file` covering different archetypes:
- **Zero code overflow**: no characters clipped on the right edge of dark code cards.
- **Orbital & diagram integrity**: on `cycle-loop`, all 4 peripheral step cards must be visible and properly positioned around the ring.
- **Unboxed brand icons**: official logos (Rust, Python, Laravel, Discord, etc.) must be large, crisp, and not trapped in tiny grey boxes.
- **Clean chrome**: when `hideFooter: true`, no stray `02 / 24` counter on the left edge.
- **No unwanted subtitles**: `captions` must be `false` unless explicitly requested by the user.

## 3. Final MP4 Technical Audit (`scripts/audit-mp4.mjs`)
- `ok: true`, `issues: []`
- Native `1920×1080`, `30 fps`, `h264` (`libx264 -crf 17`), `aac`
- `avDriftSec < 0.2s`
- Full untouched audio duration when using `--audio-track`.
