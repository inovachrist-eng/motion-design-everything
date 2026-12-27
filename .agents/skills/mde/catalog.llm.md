# MDE v7 Layout & Component Catalog (Auto-Generated)

> Do not edit manually. Run `npm run docs:sync` after modifying `LayoutRegistry` or `component-manifest.ts`.
> All MDE v7 scenes use canonical `key` and unified `content` payload.

Total registered layouts: **29**

| Layout ID | Family | Dur (min–max) | Required `content.*` | Targetable Slots |
|---|---|---|---|---|
| `cinema-title` | `cinema-media` | 3–18s | — | `title`, `subtitle?`, `badge?`, `stage` |
| `collage-nostalgia` | `cinema-media` | 4–22s | `content.items` | `title`, `subtitle?`, `items[i]` |
| `split-story` | `cinema-media` | 4–20s | — | `title`, `subtitle?`, `items[i]` |
| `video-overlay-card` | `cinema-media` | 3–22s | `content.mediaRef` | `title`, `subtitle?`, `content.video`, `callouts[i]` |
| `code` | `code-terminal` | 4–24s | `content.lines` | `title`, `subtitle?`, `content.code` |
| `code-evolution` | `code-terminal` | 4–24s | `content.beforeLines`, `content.afterLines` | `title`, `content.before`, `content.after` |
| `hybrid-tool-cards` | `code-terminal` | 4–20s | `content.tools` | `title`, `tools[i]` |
| `data-chart` | `data-viz` | 4–26s | `content.type`, `content.points` | `title`, `subtitle?`, `bars[i] (bar only)`, `points[i] (line only)` |
| `donut-breakdown` | `data-viz` | 4–24s | `content.segments` | `title`, `content.ring`, `content.center`, `segments[i]` |
| `editorial-data` | `data-viz` | 3–18s | — | `title`, `subtitle?` |
| `latency-brace` | `data-viz` | 4–18s | — | `title` |
| `before-after` | `editorial-2d` | 4–24s | `content.before`, `content.after` | `title`, `content.before`, `content.after`, `content.verdict` |
| `chapter-card` | `editorial-2d` | 2–14s | — | `title`, `subtitle?`, `stage` |
| `character-stage` | `editorial-2d` | 3–26s | `content.characterRef` | `title`, `character:<ref>`, `dialogue[i]`, `stage` |
| `comparison-arena` | `editorial-2d` | 4–20s | `content.items` | `title`, `items[i]` |
| `comparison-matrix` | `editorial-2d` | 4–22s | `content.rows` | `title`, `rows[i]` |
| `cycle-loop` | `editorial-2d` | 4–22s | `content.steps` | `title`, `content.center`, `steps[i]` |
| `decomposition-tree` | `editorial-2d` | 4–24s | `content.branches` | `title`, `content.root`, `branches[i]` |
| `flow-diagram` | `editorial-2d` | 4–24s | `content.sources`, `content.target` | `title`, `subtitle?`, `sources[i]`, `content.target` |
| `inline-char-diff` | `editorial-2d` | 3–16s | — | `title`, `content.left`, `content.right` |
| `kinetic-text` | `editorial-2d` | 2–16s | — | `title`, `subtitle?`, `badge?`, `stage` |
| `metaphor-diagram` | `editorial-2d` | 5–28s | `content.kind` | `title`, `subtitle?`, `nodes[i]`, `flows[i]` |
| `migration-grid` | `editorial-2d` | 4–20s | `content.items` | `title`, `items[i]` |
| `punchline` | `editorial-2d` | 2–14s | — | `title`, `subtitle?`, `content.statement` |
| `strikethrough-stamp` | `editorial-2d` | 3–16s | `content.claim` | `title`, `content.claim`, `content.stamp`, `content.reality` |
| `timeline-rail` | `editorial-2d` | 4–24s | `content.milestones` | `title`, `subtitle?`, `milestones[i]` |
| `isometric-voxel` | `spatial-3d` | 4–22s | `content.layers` | `title`, `subtitle?`, `layers[i]` |
| `spatial-3d` | `spatial-3d` | 4–24s | — | `title`, `subtitle?`, `nodes[i]` |
| `browser-tour` | `web-capture` | 5–28s | — | `title`, `subtitle?`, `stage` |
