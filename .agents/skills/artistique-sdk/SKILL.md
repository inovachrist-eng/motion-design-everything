---
name: artistique-sdk
version: 0.1.0
description: Ancien format de scènes de MDE (`@motion-studio/artistique`), utile seulement pour modifier son code ou les sites qui l'emploient. Pour faire une vidéo, utiliser le skill `mde`.
---

# Artistique SDK (`@motion-studio/artistique`)

## When to use
Use this skill whenever creating a product presentation, explainer, tutorial, or long-form video (2 minutes to 1h+) through Motion Studio MCP.

## Why Artistique instead of raw HTML/Canvas
- **Zero raw CSS or `<canvas>` boilerplate**: The SDK compiles real **Tailwind CSS v4** utilities and crisp **Lucide SVG icons** automatically.
- **Automatic GSAP choreography**: Every `.art-item` and `.art-card` animates cleanly in and out with `window.seekTo(seconds)`.
- **Human Neural Voiceover per scene**: Uses `msedge-tts` (e.g. `fr-FR-HenriNeural`, `en-US-AndrewNeural`) with automatic scene duration calculation (`Math.max(minDuration, voiceDuration + 0.85s)`).
- **Scales to 1h+ videos**: Chunked scene-by-scene rendering with SHA-256 content-addressed MP4 cache — constant RAM and instant re-renders when editing a single scene.

## Spec Contract (`ArtistiqueVideoSpec`)
```json
{
  "title": "Product Presentation",
  "format": "16:9",
  "theme": "light-editorial",
  "fps": 30,
  "voice": "fr-FR-HenriNeural",
  "voiceRate": "+4%",
  "scenes": [
    {
      "id": "intro",
      "layout": "hero",
      "badge": { "icon": "sparkles", "text": "INTRO" },
      "title": "Build faster with Mapper",
      "highlight": "Mapper",
      "subtitle": "Dynamic multi-tenant backend.",
      "voiceover": "Spoken narration for this chapter."
    }
  ]
}
```

## Available Lucide Icons
`database`, `layers`, `zap`, `shield`, `cpu`, `globe`, `code`, `terminal`, `sparkles`, `check`, `arrow-right`, `lock`, `rocket`, `activity`, `bot`, `server`, `clock`, `award`.

## Execution via MCP
1. Write the JSON spec file (e.g. `project/motion/spec.json`).
2. Call MCP tool `render_artistique_video` with `spec_path`, `output_path`, and optional `beat_path`.
3. Inspect the returned `previews` PNGs to verify typography, contrast, and alignment.
