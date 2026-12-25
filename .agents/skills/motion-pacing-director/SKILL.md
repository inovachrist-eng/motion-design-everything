---
name: motion-pacing-director
description: Enforces living 3-8s beat pacing, Respiration/Punchline/Schematic alternation, unboxed brand icons, disciplined 3D usage, and subtle procedural SFX pairing in Motion Studio videos.
---

# Motion Pacing Director

Use this skill when structuring any MDE v5 storyboard or `.mde.json` timeline.

## 1. Anti-Static Beat Rule (CRITICAL)
- **Never leave a screen static for > 6–8 seconds.**
- Either cut scenes every **3 s to 8 s** aligned to real voice pauses (`voice.analysis.json`), OR use intra-scene `beats[]` (`atSec`, `action: 'reveal' | 'focus' | 'strike' | 'stamp' | 'pan'`) so a visual event fires every 3–5 seconds.
- Always keep **1.0 s – 1.5 s breathing room** after a diagram finishes building before cutting.

## 2. Three-Shot Rhythm Alternation
Never stack 3 identical heavy layouts in a row. Alternate:
1. **Respiration (`chapter-card`)**: 2–3 s, bold left-aligned title + orange line + chapter tag.
2. **Punchline (`punchline` / `strikethrough-stamp`)**: 3–5 s, 60–70% warm paper whitespace, 1 giant concept (`TENDANCE ≠ PREUVE`).
3. **Schematic (`decomposition-tree`, `flow-diagram`, `cycle-loop`, `comparison-matrix`, `migration-grid`, etc.)**: max 3–5 active nodes, Focus Dimming (`opacity: 0.35`) on inactive siblings.

## 3. Icons & Code Rules
- **Brand logos (`simple-icons`)**: Render **unboxed** (no grey square `<div>` container), large (`48–68px`), in official brand hex color with subtle drop-shadow.
- **UI icons (`lucide`)**: Small (`18–24px`), used only as semantic markers.
- **Code blocks (`CodeSurface`)**: Always use VS Code Dark+ / `#1E1E1E` chrome with `#252526` header, `#2D2D2D` gutter, `whitespace-pre-wrap` + auto-fit font scaling so zero characters ever clip.

## 4. Disciplined 3D & WebGL Shaders
- **3D allowed ONLY for**: `isometric-voxel` architecture stacks or clean Z-depth layer reveals. NEVER rotate text or screenshots continuously.
- **WebGL `grain-gradient` / `mesh-gradient` shaders**: Use selectively on intro, outro, or major act transitions with harmonised palettes and deterministic `seekTo(t)` time.

## 5. Subtle Sound Design (SFX)
- Enable `direction.sfx: true` so subtle offline SFX (`whoosh-pan`, `pop-card`, `strike-red`, `stamp-thud`, `chime-ok`, `tick-packet`) mix automatically at `-20 dB` beneath the voiceover.
