---
name: artistique-sdk
version: 0.1.0
description: Former scene format of MDE (`@motion-studio/artistique`), useful only to change its code or the sites that use it. To make a video (« faire une vidéo »), use the `mde` skill.
---

# Artistique SDK (`@motion-studio/artistique`)

## When to use
Only to maintain the code of `@motion-studio/artistique` or a site that already uses it. To make a video, use the `mde` skill.

## Why Artistique instead of raw HTML/Canvas
- **Zero raw CSS or `<canvas>` boilerplate**: The SDK compiles real **Tailwind CSS v4** utilities and crisp **Lucide SVG icons** automatically.
- **Automatic GSAP choreography**: Every `.art-item` and `.art-card` animates cleanly in and out with `window.seekTo(seconds)`.
- **Human Neural Voiceover per scene**: Uses `msedge-tts` (e.g. `fr-FR-HenriNeural`, `en-US-AndrewNeural`) with automatic scene duration calculation (`Math.max(minDuration, voiceDuration + 0.85s)`).
- **Scales to 1h+ videos**: Chunked scene-by-scene rendering with SHA-256 content-addressed MP4 cache — constant RAM and instant re-renders when editing a single scene.

## Film authoring
Films are authored exclusively in `film.mdsl` using the `mde` skill (`.agents/skills/mde/`). `film.json` is generated internally by Motion Studio for the render engine and is never written or read directly.

## Available Lucide Icons
`database`, `layers`, `zap`, `shield`, `cpu`, `globe`, `code`, `terminal`, `sparkles`, `check`, `arrow-right`, `lock`, `rocket`, `activity`, `bot`, `server`, `clock`, `award`.

## Execution via MCP
1. Author the film in `film.mdsl` with `project_write` (see the `mde` skill).
2. Preview frames with `project_preview` to verify typography, contrast, and alignment.
3. Render the video with `project_render` and `project_render_status`.
