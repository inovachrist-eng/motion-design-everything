---
name: editorial-tech-motion
description: Editorial Tech Motion Design system specification for Motion Studio (MDE v5). Enforces semantic paper/charcoal contrast, 16 visual archetypes, exact easing physics, SVG stroke-dashoffset connectors, and strict anti-patterns.
---

# Editorial Tech Motion Design — Optional Visual World Preset

> **Note**: This is an **optional preset** for calm technical explainers. It is NOT mandatory for all videos — follow `motion-design-everything/SKILL.md` for the universal visual craft floor, and let the brief define `tokens.mde.json` + `vision.mde.json`.

## 1. Core Philosophy
1. **Audio-Synced Disclosure**: Never dump a complete diagram on frame 1. Each spoken proposition triggers one atomic visual event (node reveal, SVG edge draw, badge, strikethrough, stamp, or camera pan).
2. **Spatial Continuity over Hard Cuts**: Treat the screen as a window onto an infinite canvas. Use smooth directional pans (`cameraMove`: `pan-up`, `pan-down`, `pan-left`, `pan-right`, `zoom-in`, `zoom-out`) to move between macro and detail.
3. **Semantic Light / Dark Contrast**: Legacy / reference / existing systems live on **white cards** (`#FFFFFF`). Target / terminal / modern code / new architecture live on **charcoal dark cards** (`#1A1918` or VS Code `#1E1E1E`).
4. **Refutation by Persistence**: Never abruptly delete a misconception. Show it, draw an animated red strikethrough (`#DC2626`, `250ms`), dim it to `opacity: 0.30`, then land a tilted stamp (`-4deg` to `+3deg`, spring).
5. **Visible Editorial Honesty**: Simplified diagrams, fictional examples, or benchmarks carry a monospace `sourceTag` (`Exemple`, `schéma`, `durées illustratives`, `Selon [Source]`).

## 2. Design Tokens
- **Warm Paper Canvas**: `#FAF7F2` with `radial-gradient(rgba(20,18,15,0.05) 1px, transparent 1px)` (`20px × 20px`). NEVER use pure `#FFFFFF` as global background and NEVER use global dark mode (reserve dark surfaces for technical target cards or WebGL shader act breaks).
- **Light Card**: `#FFFFFF`, `border: 1px solid rgba(20,18,15,0.06)`, `border-radius: 14px`, soft shadow.
- **Dark Card**: `#1A1918` (or `#1E1E1E` for VS Code `CodeSurface`), text `#F5F2EB`, `border-radius: 14px`.
- **Primary Accent (Burnt Orange `#E85D22`)**: Max **10–15%** of frame area. Used for title pills, active states, traveling data packets, key milestones, active progress bars.
- **Cost / Latency / Warning (`#D99B26`)**: Exclusively for operational cost, latency, waiting gauges, warnings.
- **Success / Validation (`#229A52`)**: Checkmarks, `=` badges, validated stamps, passing builds.
- **Error / Refutation (`#DC2626`)**: Animated strikethroughs, compiler errors, `≠` badges, inline char diffs.
- **Borders & Patterns**:
  - `1.5px dashed #E85D22`: System perimeter enclosing multiple components.
  - `1.5px dashed rgba(20,18,15,0.25)`: Logical group, security constraint (`🔒`), or pending/unmigrated item.
  - `-45deg` diagonal hatches (`.hatched-zone`): I/O wait, network latency, skipped steps (`-`), or remaining work.

## 3. Typography
- **Display H1**: Geometric ExtraBold/Black (`Plus Jakarta Sans` / `Inter`), UPPERCASE for chapters, tight tracking (`-0.02em`), `#141413`, 1–2 key words inside an orange pill (`#E85D22`, `#FFFFFF`, `border-radius: 8px`).
- **Technical / Metadata**: Monospace (`JetBrains Mono`) for code, CLI commands, routes, chapter tags (`— CHAPITRE 05`), counters (`3 / 6 validés`), and `sourceTag`.

## 4. 16 Scene Archetypes
1. `chapter-card` — Orange line draw -> `CHAPITRE XX` mono -> H1 reveal + orange pill wipe.
2. `pill-header-canvas` / `flow-diagram` — Top-left pill header + dashed `Exemple` tag + animated Bézier wires & traveling `6-8px` packets.
3. `decomposition-tree` — Left anchor card -> orthogonal SVG connectors (`stroke-dashoffset`) -> 2–4 right cards.
4. `before-after` — White legacy card vs dark `#1A1918` target card (optional `scannerWipe: true` orange beam).
5. `parallel-pipeline` (`flow-diagram`) — Dual Bézier paths converging to `=`/`≠` comparator + live counter.
6. `cycle-loop` — Circular neutral track, 4 peripheral white pills, sweeping orange arc, live `ITÉRATION X` center.
7. `strikethrough-stamp` — Claim -> red strikethrough -> `0.30` ghosting -> tilted spring stamp.
8. `editorial-data` — `dot-matrix`, `segmented-bar` (hatched remaining), `async-timeline`, `tradeoff-triangle`.
9. `comparison-matrix` — Table with unboxed brand icons, green checks, red pills, hatched `-` cells, orange callouts.
10. `isometric-voxel` — Flat-shaded isometric wireframe + cascading `30ms` stagger voxel drop (disciplined 3D).
11. `timeline-rail` — Horizontal rail turning orange at milestone + vertical detail branch.
12. `odometer-metric` — High-speed rolling counter with subtle vertical motion blur + amber `#D99B26` comparison bars.
13. `migration-grid` — Folder header + `0 / 6 validés` flipping dashed grey cards to white + orange badge.
14. `hybrid-tool-cards` — White cards with embedded `#1A1918` `$ command` mini-terminal + `warning`/`ok` badge.
15. `inline-char-diff` — Side-by-side cards highlighting the exact differing character in red + red flag badge.
16. `latency-brace` — Dual timelines sharing a hatched I/O wait zone + horizontal brace + amber `⏱ même attente`.

## 5. Strict Anti-Patterns & Hard Zero-Tolerance Constraints (FORBIDDEN)
- Pure `#FFFFFF` scene background or global dark mode.
- **ZERO off-token electric blues** (`#2563EB`, `#38BDF8`, `#60A5FA`, `#3B82F6`) in editorial UI accents — use `TOKENS` (`#E85D22`, `#D99B26`, `#229A52`, `#DC2626`).
- **ZERO duplicate scenes, titles, or voiceovers** (never recycle template slides with modulo to fill a duration!).
- **ZERO meta-prompt leaks** on screen (`rythme éditorial`, `3-6s par beat`, `placeholder`, `TODO`, `MDE v5`, `Living Cinema`).
- **WCAG contrast on `#1A1918` dark cards**: use `#4ADE80` for success checks and `#F5F2EB` for text — never dark green on charcoal.
- **Anchored SVG connectors**: always draw with dynamic `getTotalLength()` + `stroke-dashoffset`; never float orphan dots before wires finish drawing.
- **Orange `#E85D22` <= 15%** of frame area.
- Linear easing ONLY for traveling data packets & continuous progress bars.

## 6. Mandatory 3-Pass Authoring Pipeline
1. **Pass 1 — Narrative Breakdown (Markdown, 0 JSON)**: Decompose the REAL script into 6–8 chapters and unique beats faithful to every named fact/number.
2. **Pass 2 — Modular Chapter JSONs**: Write `chapters/ch01.json` .. `ch0N.json` (never dump 60 scenes in one JSON call), then assemble via `scripts/merge-chapters.mjs`.
3. **Pass 3 — Blocking QA + Contact Sheet**: Run `scripts/validate-mde.mjs` (must exit 0) and `--preview-only` to visually inspect PNGs BEFORE launching a full 1080p render.
