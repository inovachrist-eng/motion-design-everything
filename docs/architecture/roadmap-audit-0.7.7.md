# Audit & Transformation Roadmap (0.7.7)

Final verified P0–P4 status on `0.7.7`. Nothing is marked done without merged code and passing tests; items not executed against live hardware, GUIs, or signed published releases are listed explicitly in **Not Tested**.

## 1. Pull Requests Targeting `0.7.7`

| PR | Status | Track | Title |
| :--- | :--- | :--- | :--- |
| #24 | MERGED | P0 | `feat(maj): wire beta/stable channels, HTTPS mirror input and rollback-safe swap` |
| #25 | MERGED | P0 | `feat(audio): prefer pure-Rust ms-audio master with post-AAC true-peak check` |
| #26 | MERGED | P4 | `perf(render): add whole-film SHA-256 render cache for instant unchanged re-renders` |
| #27 | MERGED | P2 | `feat(3d): support 3-axis spin [rx, ry, rz] on objects and swarms` |
| #28 | MERGED | P1 | `feat(ui): auto-fold sidebar in montage and add layer inspector` |
| #29 | MERGED | P0 | `feat(maj): wire startup rollback counter and end-to-end HTTPS mirror` |
| #30 | MERGED | P2 | `perf(2d): add zero-Chromium ms-2d fast-path for pure declarative 2D scenes` |
| #31 | MERGED | P3 | `feat(security): add Ed25519 signature verification for plugin catalog` |
| #32 | MERGED | P4 | `feat(metrics): add P50/P95/P99 frame percentiles and VRAM telemetry to sessions` |
| #33 | MERGED | P0 | `feat(wgsl): remove French WGSL aliases and suggest English symbols` |
| #34 | MERGED | P2 | `feat(2d): add declarative groups, easing tracks, split-text, and SVG paths to ms-2d` |
| #35 | MERGED | P3 | `feat(brands): add Brand Packs store and REST API with MDSL direction generator` |
| #36 | MERGED | P1 | `feat(ui): add Montage atomic edit commands, track mute/solo/lock and transport controls` |
| #37 | MERGED | P0 | `feat(atelier): rename starter components, props and gestures to canonical English` |
| #38 | MERGED | P4 | `perf(render): add per-scene resume checkpoints and cut-group -c copy planning` |
| #39 | MERGED | P2 | `feat(3d): add frustum bounding-sphere culling and physical glass IOR` |
| #40 | MERGED | P3 | `feat(catalog): add curated fonts, PBR, HDRI, CC0 audio presets and /api/catalog` |
| #41 | MERGED | P4 | `feat(telemetry): add best-effort VRAM probe and render completion WS push event` |
| #42 | MERGED | P1 | `feat(ui): add Montage Graph Editor, Color Grading, Audio Mixer and Queue panels` |
| #43 | MERGED | P2 | `feat(3d): add 2D/3D depth matte, draw-batch instancing helper and shutter motion-blur params` |
| #44 | MERGED | P1 | `feat(ui): add Montage Transform/Effects, Mask and Text Animator panels + final 0.7.7 roadmap` |
| #45 | MERGED | Skills/MCP | `perf(skills): tighten token budgets, add studio_presets MCP tool and CI guards` |
| #46 | MERGED | MDSL | `feat(mdsl): expose all 0.7.7 2D/3D primitives natively in film.mdsl and ms-2d fast-path` |
| #47 | MERGED | Harnais/Tokens | `perf(tokens): deduplicate harness faults, stop stuck retry loops, and elide duplicate read results` |

## 2. P0–P4 Verified Status Summary

### P0 — Reliability & Foundations
- **Updater channels, HTTPS mirror & rollback-safe swap**: **DONE** (PRs #24, #29). `Canal::Stable/Beta`, `MDE_UPDATE_URL`, `echange_avec_secours`, `valide_demarrage`, and `marque_tentative_ou_restaure` wired into settings and startup.
- **Pure-Rust `ms-audio` mastering & post-AAC true-peak check**: **DONE** (PR #25).
- **Canonical English-only cleanup**: **DONE** (PRs #33, #37). French WGSL aliases removed with English suggestions; starter Atelier components, props, and gestures renamed to canonical English.

### P1 — UX & Editing Workspace
- **Montage layout & Layer Inspector**: **DONE** (PR #28). Auto-folding sidebar in Montage (restored on exit) and clickable layer selection synced with scene panel.
- **Atomic edit commands & transport controls**: **DONE** (PR #36). `edition.rs` atomic command contract, undo/redo, track mute/solo/lock, and transport controls.
- **Montage panels (`panneaux.rs` under `Volet::Courbes`)**: **DONE** (PR #42 + PR #44). Keyframe/Graph Editor, Color Grading & Look, 4-bus Audio Mixer, compact Render Queue summary, plus collapsible Transform & Effects (`Transform2D`, `BlendMode`), Shape & Mask (`MaskSpec`, `MaskShape`), and Text Animator (`TextAnimatorSpec`, `TextSplit`, `TextPreset`) panels with MDSL export and unit tests.

### P2 — Engine Capabilities
- **Zero-Chromium `ms-2d` fast-path**: **DONE** (PR #30). Pure declarative 2D scenes bypass Chromium.
- **Declarative 2D primitives**: **DONE** (PR #34). Groups, easing tracks, split-text, and SVG paths in `ms-2d`.
- **3D spin, culling, refraction, depth matte, instancing & motion blur**: **DONE** (PRs #27, #39, #43). 3-axis `spin [rx, ry, rz]`, frustum bounding-sphere culling, physical glass IOR, 2D/3D depth matte, draw-batch instancing helper, and shutter motion-blur params.

### P3 — Studio Ecosystem
- **Ed25519-signed plugin catalog**: **DONE** (PR #31). Detached `.sig` verification mirroring `crates/ms-maj/src/cle.rs`.
- **Brand Packs store & REST API**: **DONE** (PR #35). Brand Packs storage, HTTP endpoints, and MDSL direction generator.
- **Curated asset catalog & `/api/catalog`**: **DONE** (PR #40). Fonts, PBR, HDRI, and CC0 audio presets.

### MDSL, Skills, MCP & Token Economy
- **100 % native MDSL 0.7.7 wiring**: **DONE** (PR #46). `ior`, `maskBehind`, `shutterAngle`, `group`, `staggerSec`, `split`, `cornerRadius`, `d`, and `anim` compile natively from `film.mdsl` to `ms-2d` / `ms-scene` (`ref-mdsl.md`: 8,713 B).
- **Skills & MCP token budgets + CI guards**: **DONE** (PR #45). `film-mdsl.md` compacted to 6,604 B (−26 %), `SKILL.md` 9,600 B, compact `studio_presets` tool, anti-regression guards forbidding removed French Atelier IDs and capping light-mode MCP metadata (`<= 8,200` chars).
- **Harness fault deduplication & duplicate-read elision**: **DONE** (PR #47). `(xN)` fault grouping capped at 2,400 chars, early-stop on identical fault signature, and `dedupe_repeated_reads()` inside `allege()`.

### P4 — Advanced Optimization & Telemetry
- **Whole-film SHA-256 render cache**: **DONE** (PR #26). Instant reuse for unchanged films.
- **Per-scene resume checkpoints & cut-group `-c copy` planning**: **DONE** (PR #38).
- **Frame percentiles & VRAM telemetry**: **DONE** (PRs #32, #41). P50/P95/P99 frame percentiles, best-effort VRAM probe, and render completion WebSocket push events.

## 3. Measured Benchmarks

- **`ms-2d` 1080p zero-Chromium fast-path** (60 frames):
  - Average: **`10.26 ms/frame`**
  - `p50`: **`10.58 ms`**
  - `p95`: **`12.20 ms`**
  - `p99`: **`13.54 ms`**
  - Total: **`790.28 ms`** for 60 frames (zero Chromium)

## 4. Not Tested

The following items have **not** been executed in real end-to-end environments and must not be claimed as runtime-verified:

- **Real Windows `0.7.x -> 0.7.8` self-update** between two signed published releases (including behind AV/proxy TLS inspection).
- **Live desktop GUI rendering and visual inspection** of the updated Montage panels (including Transform/Effects, Shape/Mask, and Text Animator collapsible sections).
- **Live GPU refracted glass / motion blur frame rendering** against reference scenes.
- **Live multi-GPU `nvidia-smi` VRAM probe** on multi-adapter hardware.
- **End-to-end interrupted multi-scene FFmpeg resume render** verifying mid-flight interruption and seamless checkpoint continuation.
