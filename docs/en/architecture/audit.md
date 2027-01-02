# Technical & Performance Audit: Motion Studio

> Date: 2026-12-25 | Commit: `78d8cbe` (`main`) | Mode: Read-only (Phase 1)

---

## 1. Actual organisation of the project: the "Dual-Engine Split"

A full exploration of the repository reveals a critical architectural reality: **the project contains two independent engines that do not communicate with each other**.

### Plane A: Rust Control Plane & UI (`crates/*`, `apps/dashboard`, `portail`)
- **Working Rust crates**:
  - `crates/ms-core`: business models (`Workspace`, `Project`, `Video`, `Scene`, `RenderJob`, `RenderProfile`), `PathGuard` (`security.rs`), errors (`CoreError`).
  - `crates/ms-db`: SQLite through `sqlx` with 4 migrations (`0001_init.sql` to `0004_observability.sql`).
  - `crates/ms-api`: Axum server on `127.0.0.1:4789` (REST + WebSocket + `Origin` guard + metrics per request).
  - `crates/ms-metrics`: live CPU/RAM/latency collection (`sysinfo`), 300-point ring buffer, render comparator and recommendation generator.
  - `crates/ms-analyzer`: scanner of external React/Vite projects (extraction of CSS tokens, detection of components, similarity computation).
  - `crates/ms-worker-host`: job supervisor (`RenderManager`) and TTS bridge (`tts.rs`).
  - `crates/ms-runtime`: Windows binary with a tray icon (`tray.rs`), serving `portail/dist` or `apps/dashboard/dist`.
- **Major flaw of Plane A**: in `crates/ms-worker-host/src/lib.rs` (`render_scene_ffmpeg`, lines 222–260), the video render starts neither Remotion, nor Node, nor Artistique: it generates simple **plain colour rectangles through FFmpeg `lavfi`** (`color=c={bg}:s={width}x{height}:r={fps}:d={duration_secs}`).
- **Frontend duplication**: `apps/dashboard` and `portail` have almost identical `package.json` files (React 19, Vite 8, Tailwind v4, GSAP, Motion, Three.js, Lottie, HyperFrames). In addition, `apps/dashboard/package-lock.json` is committed inside an npm workspace member.

### Plane B: Artistique Engine / MDE v4 (`packages/artistique`, `scripts/*`)
- **What actually produces the videos today**:
  - `packages/artistique/src/types.ts`: TypeScript contract `.mde.json` (`ArtistiqueVideoSpec` / `MdeProjectSpec`).
  - `packages/artistique/src/resolver.ts`: dependency injection resolver (`imports.assets`, `imports.web`, `imports.data`, `imports.audio`).
  - `packages/artistique/src/compiler.ts`: HTML/Tailwind v4 compiler + Lucide SVG icons + GSAP timeline (13 fixed layouts).
  - `scripts/render-artistique.mjs`: complete orchestrator (Edge Neural TTS → Tailwind v4 compilation → Chrome CDP workers → JPEG pipe to FFmpeg → `xfade` merge in batches of 8 → final concat).
  - `scripts/capture-web.mjs`: website capture through `playwright-core` + system Chrome.
  - `scripts/search-stock-media.mjs`: Wikimedia Commons search without an API key.
- **Major flaw of Plane B**: totally disconnected from SQLite, from `RenderManager`, from `ms-metrics`, from versioning and from the UI.

### Skeleton or disconnected packages
| Package / App | Actual state |
|---|---|
| `packages/shared-schemas/src/index.ts` | 1 line (`SHARED_SCHEMAS_VERSION = '0.1.0'`), **0 schemas**. |
| `apps/render-worker/src/index.ts` | 25 lines of TS interfaces only, no executable worker. |
| `packages/media-engine/` | `package.json` alone, no `src/` folder. |
| `packages/scene-library/src/templates.ts` | 4 static descriptors referencing `'remotion'` (not installed). |
| `packages/component-registry/src/registry.ts` | 2 mocked entries (`SharedButton`, `SharedHero`). |
| `packages/video-engine/src/*` | `brand-kit.ts`, `gsap-bridge.ts`, `profiles.ts`: never imported by `render-artistique.mjs`. |

---

## 2. Actual flows observed

1. **Actual Video Flow (MDE v4)**:
   `Agent / Human` → writes `*.mde.json` → `MCP render_mde_project` (or CLI) → `execFileAsync('node', ['scripts/render-artistique.mjs'])` → `resolveMdeProject()` (calls `capture-web.mjs` in `spawnSync`) → `synthesizeSceneAudio()` (`tts-local.mjs` + `ffprobe`) → `compileTailwind()` → `compileSceneHtml()` → `3 Chrome CDP workers` → `Page.captureScreenshot(jpeg)` → pipe `ffmpeg libx264` → `mergeBatchWithXfade` (batches of 8) → `concat` → `.mp4`.
2. **Control Plane Flow (Rust)**:
   `MCP create_video / create_scene / render_video` → HTTP `127.0.0.1:4789` → `ms-api` → SQLite → `RenderManager::spawn_render` → `ffmpeg lavfi color=...` → `.mp4` (plain coloured screen).

---

## 3. Classification of capabilities

| Capability | State | Verified justification |
|---|---|---|
| Offline HTML + Tailwind v4 compilation | **EXISTING** | Working and tested (`artistique.test.ts`). |
| Neural TTS (Edge) + SAPI fallback + loudnorm | **EXISTING** | Working (`tts-local.mjs`, `render-artistique.mjs`). |
| Scene cache by SHA-256 (atomic write) | **EXISTING** | Working (`render-artistique.mjs`, commit `78d8cbe`). |
| Rust API + SQLite + Metrics + Analyzer | **EXISTING** | Well structured, compiles, with migrations and tests. |
| `.mde.json` format (DI assets/web/data/audio) | **PARTIAL** | Expressive for slides, but without Zod validation or partial patch. |
| MCP server (`apps/mcp-server`) | **FRAGILE** | 22 tools including duplicates, hardcoded Windows paths, 15 min blocking render, 1 Resource, 1 Prompt. |
| Web Capture (`capture-web.mjs`) | **FRAGILE** | Works but **zero SSRF protection**. |
| Unified video render | **FRAGILE** | Dual-Engine Split (Rust `lavfi` vs Node CDP). |
| Scene Graph independent of React | **ABSENT** | HTML generated by concatenating templates in `compiler.ts`. |
| Independent frame-based Timeline | **ABSENT** | GSAP animations hardcoded in seconds in `compiler.ts`. |
| Quality Engine (detection of overflow/orphans) | **ABSENT** | No visual or structural check before the render. |
| Synchronised subtitles / audio alignment | **ABSENT** | No SRT/VTT generation and no synchronised overlay. |
| Multi-Agent Architecture & Permissions | **ABSENT** | Not implemented (to be deferred to Horizon 3). |

---

## 4. Performance Audit: Why the PC slowed down so much

### Hardware configuration measured
- **CPU**: `Intel(R) Core(TM) i5-7300U @ 2.60GHz` (**2 physical cores / 4 logical threads**)
- **RAM**: **7.9 GB**
- **Load of a typical build (`tailwind-documentary`)**: 24 scenes × ~24 s × 30 fps ≈ **17,280 1920×1080 frames**.

### The 6 bottlenecks identified in the code

1. **Massive CPU oversubscription (`scripts/render-artistique.mjs:36, 260–280`)**:
   - The default `--concurrency 3` starts **3 full instances of headless Chrome** in parallel + **3 simultaneous `ffmpeg -c:v libx264 -preset fast` processes**.
   - Without `-threads`, `libx264` allocates by default `1.5 × logical threads = 6 threads` per encoder → **18 encoding threads + 3 multi-process browsers on 2 physical cores**. Result: CPU saturation at 100% and permanent *context switching*.
2. **RAM saturation & disk swap (7.9 GB host)**:
   - 3 headless Chromes (~400–700 MB each = 1.5–2.1 GB) + 3 FFmpeg 1080p pipelines + Node + IDE/OS exceed the available physical RAM and trigger massive swapping to the Windows page file.
3. **Full-screen SVG `<feTurbulence>` filter + double `blur-3xl` recomputed at each frame (`packages/artistique/src/compiler.ts:482–495`)**:
   - Each 1920×1080 frame forces Chromium to recompute 2 `blur-3xl` halos (640px/560px) and an `<svg><filter><feTurbulence type="fractalNoise"/></filter><rect width="100%" height="100%"/></svg>` over **17,280 frames**. This is the most expensive operation in software/iGPU rasterisation.
4. **30 fps capture of ~22 seconds of almost static pictures (`scripts/render-artistique.mjs:285–297`)**:
   - On a 24 s scene, the GSAP entrance finishes around `1.2s` and the exit begins at `23.65s`. For ~22 s, only `#art-progress` (a 6px bar) moves, but the engine performs 720 CDP WebSocket round trips (`Runtime.evaluate` + `Page.captureScreenshot` JPEG + base64) per scene.
5. **Double encoding & simultaneous decoding of 8 1080p streams (`scripts/render-artistique.mjs:318–375`)**:
   - `mergeBatchWithXfade` decodes 8 1080p MP4s simultaneously in RAM and re-encodes all 8 scenes in `libx264 -crf 18` without a `-threads` limit.
6. **No low OS priority & swelling of the disk cache**:
   - No `BELOW_NORMAL` priority on Chrome/FFmpeg (the OS and the UI freeze).
   - `.artistique-cache` already takes up **898.03 MB (2,049 files)** without an LRU/TTL eviction policy.

---

## 4.bis Audit of Audio / Voice / Scene Synchronisation

Analysis of the audio/video pipeline reveals **5 structural defects** that explain the bad synchronisation between the voice, the sound effects, the music and the scenes:

1. **Dead silences of 5 to 8 seconds per scene (`scripts/render-artistique.mjs:115`, `tailwind-doc.mde.json`)**:
   - The scene duration is computed by `Math.max(minDur, Math.ceil((audio.durationSec + 0.9) * 10) / 10)`.
   - But `tailwind-doc.mde.json` sets `minDuration: 24..26` while a French voice-over of ~70 words at `+2%` lasts ~16–19 s → **5 to 8 seconds of empty silence and frozen screen** at the end of almost every scene.
2. **Visual reveal disconnected from the narration (`scripts/tts-local.mjs:27–38`, `packages/artistique/src/compiler.ts:500–535`)**:
   - `tts-local.mjs` ignores the `WordBoundary` / `SentenceBoundary` events provided by `msedge-tts` and keeps only the raw `.mp3`.
   - Without word/sentence timestamps, all the cards, statistics, lines of code and bars appear in the **first 1.2 seconds**, while the narrator talks about them during the following 18 seconds.
3. **Cumulative audio/video drift in `xfade` + `acrossfade` (`scripts/render-artistique.mjs:330–355`)**:
   - `xfadeOffset` uses `probeDurationSec` (MP4 container duration) instead of offsets aligned to the exact frame; the AAC *priming* samples (~21 ms per segment) accumulated over batches of 8 scenes create a progressive A/V drift.
4. **SFX collisions & double transition fades (`scripts/render-artistique.mjs:251–258`, `compiler.ts:535`)**:
   - The SFX (`whoosh-cinematic.mp3`, `impact-bass-1.mp3`) always starts at `t = 0.000s`, in direct collision with the `acrossfade` of the previous scene and the start of the voice (`adelay=200|200`).
   - The GSAP exit fade (`dur - 0.35`) overlaps the FFmpeg `xfade` (`0.45–0.60s`), generating empty or ghost frames during transitions.
5. **No dynamic music ducking (`scripts/render-artistique.mjs:391`)**:
   - The background music is mixed at constant volume (`volume=0.09` through `amix`), without `sidechaincompress` (ducking) when the voice speaks and without clean fade-in/fade-out.

---

## 5. Visual audit of `productions/tailwind-documentary`

Direct inspection of the captures (`preview/scene-01.png`, `scene-04.png`, `scene-15.png`, `scene-18.png`) explains precisely why the result looks "ugly / slideware":
1. **Generic typography & orphan punctuation**: system font `Segoe UI`; on `scene-01.png`, the `?` ends up alone on the 4th line.
2. **"PowerPoint" monotony**: the 24 scenes share exactly the same structure (pill badge + H1 + subtitle + cards + progress bar) and the same entrance animation, then stay frozen for ~22 s.
3. **Broken web framing (`scene-15.png`)**: `yPercent: -42` scrolls `tailwindcss.com` into the middle of a grid of logos cut in two at the top of the frame.
4. **Code without syntax highlighting (`scene-04.png`)**: flat monochrome text without line numbers or diff highlighting.
5. **Cramped charts (`scene-18.png`)**: the label `5ms` barely fits in its bar on a linear scale of 378ms vs 5ms.
6. **Zero synchronised subtitles and zero visual beats** timed to the voice narration.

---

## 6. Gaps between Documentation and Reality

`docs/ARCHITECTURE.md` states the existence of:
- Windows Job Objects in `ms-worker-host` → **not implemented**.
- Local session token + `Host` check in `ms-api` → **not implemented** (only `Origin` is checked).
- Node JSON-RPC worker hosting Remotion (`apps/render-worker`) → **25-line stub**, Remotion not installed.
- Adaptive concurrency driven by `ms-metrics` → **not implemented**.
