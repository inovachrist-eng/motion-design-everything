---
name: motion-design-everything
description: Master visual-craft skill for Motion Studio (MDE v5). Inspired by Impeccable: enforces a high visual craft floor and full-stack asset/2D/3D utilization WITHOUT locking every video into one rigid aesthetic.
---

# Motion Design Everything — Visual Craft Floor

Use this skill whenever creating, directing, or auditing any video in Motion Studio (MDE v5).

## Core Principles (Craft Over Rigid Style)
1. **The Brief Wins**: Never force one palette, paper background, or flat card style across projects. Invent the right visual world for the subject in `tokens.mde.json` + `vision.mde.json` — warm editorial, crisp product SaaS, dark cinema, architectural 3D, or high-energy kinetic.
2. **Use the Full Stack — Never Flatten**: If the project declares photos (`imports.assets`), live websites (`imports.web`), real datasets (`imports.data`), or benefits from 3D depth (`spatial-3d`, `isometric-voxel`), **actually use them**. Leaving imports orphaned to produce a monochrome slide deck is a failure.
3. **Shift Visual Worlds Across Acts**: Alternate scale, texture, and energy across chapters: full-bleed Ken Burns photo hooks → clean 2D editorial breakdowns → real animated charts → dark `spatial-3d` orbital stages → live Playwright `browser-tour` demos → quiet punchlines.
4. **Precision Craft Floor (Non-Negotiable)**:
   - Strong contrast (WCAG AA+ on both light and dark surfaces; `#4ADE80` checks on dark rows).
   - Safe Zones respected — metadata and `sourceTag` sit in dedicated layout bars, never colliding with cards.
   - Brand logos rendered unboxed & large (`simple-icons`); UI icons restrained (`lucide`).
   - Code blocks use `CodeSurface` (Shiki TextMate + wrapping + auto-fit; zero right-edge clipping).
   - SVG connectors drawn with dynamic `stroke-dashoffset`; zero orphan packets.
   - Scenes `> 6s` carry progressive `cues[]` (`atSec` or `atWord`) so the canvas breathes with the voiceover.
   - **Zero Stage Directions in Narration**: keep spoken text in `voiceover`/`narration` strictly natural prose; put staging directions in `visualDirection` (enforced by `NARRATION_STAGE_DIRECTION`).
   - **Zéro plan mort `> 3,0 s` (MDE v7.1)** : toute scène doit déclencher un événement visuel (révélation cinétique, waypoint caméra 3D, choc radial, plaque photo DOF, transformation graphique) toutes les 2–3 s, ancré sur les mots exacts de l'audio (`atWord` / `atSec`). L'ancien plafond des 44 % est supprimé.
   - **Vrai espace 3D / 2.5D continu (`spatial-world`)** : privilégier la scène WebGL1 continue 6-DOF (Catmull-Rom spline, brouillard OKLab, sol perspectif, ondes de choc, bokeh 3D, plaques photo avec flou DOF, spectre 3D audio-réactif) au lieu d'empiler des diapositives HTML isolées.
   - **Zéro pantin SVG rigide & zéro clip broadcast pollué** : interdire `editorial-svg` tant qu'un rig `.riv` validé n'est pas fourni ; n'utiliser que des assets vérifiés (`assets-manifest.json`, zéro watermark, zéro *talking head*).
   - **Zéro easing `linear` & zéro recyclage de layout (`maxLayoutReuse <= 2`)** : utiliser `quintSnap`, `springCrisp`, `springHeavy`, `anticipateLaunch`, avec `stagger` et `follow-through`.
   - **Hygiène typographique française universelle** : utiliser `formatFrenchTypography()` (`&#8239;` avant `? ! ; %` et milliers, `&nbsp;` avant `: » € ¥ $`) dans tous les renderers.

## Direction Modes
Pick the mode from the brief and store it in `vision.mde.json`:
- **Documentary**: alternating photo hooks, real data charts, historical timelines, and restrained narration.
- **Keynote**: bold dark/light contrast, dramatic `spatial-3d` reveals, crisp punchlines, sharp pacing.
- **Product Demo**: live `browser-tour` captures, `CodeSurface` diffs, interactive CLI `hybrid-tool-cards`.
- **Kinetic Editorial**: tight 3–6s beats, typographic hierarchy, refutation stamps, animated flow diagrams.

## MCP-First Production Workflow
Work through the Motion Studio MCP gateway instead of bypassing it with ad-hoc scripts:
1. **`init_video_vision`** → scaffold `vision.mde.json` + `tokens.mde.json` + `storyboard.mde.json` for the brief (zero `.ts` edits required for any brand palette/fonts).
2. **`discover_layouts`** → inspect the `LayoutRegistry` by intent (`3d`, `photo`, `chart`, `code`, `website`, `flow`, `matrix`, etc.) and pick varied families across acts.
3. **`upsert_chapter`** → author modular chapters (`chapters/ch01.json..`) and get immediate blocking feedback from `validate_mde_strict` (`DUPLICATE_*`, `META_PROMPT_LEAK`, `ORPHAN_IMPORT`, `LONG_SCENE_MISSING_CUES`, `VISUAL_MONOTONY`).
4. **`render_contact_sheet`** → generate 1 PNG per scene (`--preview-only`) and visually inspect EVERY act before committing to a 1080p render.
5. **`render_artistique.mjs` / `render_mde_video`** → render native `1920×1080`, `30fps`, `libx264 -crf 17`, voice-synced with zero-drift `xfade`.
6. **`audit_mp4_output`** → verify `ok: true`, `issues: []`, `avDriftSec < 0.10s`.
