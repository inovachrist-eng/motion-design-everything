---
name: motion-pacing-director
description: Enforces living 3-8s beat pacing, Respiration/Punchline/Schematic alternation, unboxed brand icons, disciplined 3D usage, and subtle procedural SFX pairing in Motion Studio videos.
---

# Motion Pacing Director

Use this skill when structuring any MDE v5 storyboard or `.mde.json` timeline.

## 1. Anti-Static Beat Rule (TOLÉRANCE ZÉRO — MDE v7.1)
- **Zéro plan mort `> 3,0 secondes`** pendant que la voix parle (appliqué par `strictMotionRules.maxStaticHoldSec: 3.0` → `MDE_MOTION_DEAD_HOLD_EXCEEDED`).
- Déclencher un événement visuel toutes les **1,5 s à 3,0 s** : waypoint caméra 6-DOF, révélation typographique en masque, compteur à ressort, onde de choc 3D, plaque photo DOF ou pulse audio-réactif.
- **Zéro easing `linear`** et **zéro recyclage de layout `> 2` fois** sur une vidéo complète (`MDE_MOTION_LINEAR_FORBIDDEN`, `MDE_MOTION_TEMPLATE_RECYCLED`).
- **Zéro pantin SVG rigide** : remplacer tout `editorial-svg` par `spatial-world`, dataviz cinétique, collage d'archive 3D ou spectre audio-réactif 3D.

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
