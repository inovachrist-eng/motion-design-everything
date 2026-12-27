---
name: mde
description: Modular hub skill for Motion Design Everything (MDE v5). Routes agents progressively to references and specialized sub-skills for composition, animation, vector design, storytelling, and quality control.
version: 1.0.0
---

# MDE v5 — Hub de Skills Modulaire

Utilise ce skill comme point d'entrée unique avant de concevoir, modifier ou rendre une vidéo avec MDE v5. Charge uniquement la référence ou la sous-skill nécessaire à l'étape en cours.

## Routage progressif — Références
| Besoin | Fichier |
|---|---|
| Catalogue auto-généré des layouts (Single Source of Truth) | [catalog.llm.md](file:///d:/CODAGE/motion_dising/skills/mde/catalog.llm.md) |
| Architecture 3 fichiers DI & couches | [architecture.md](file:///d:/CODAGE/motion_dising/skills/mde/references/architecture.md) |
| Schéma `.mde.json` v5/v6 | [schema-reference.md](file:///d:/CODAGE/motion_dising/skills/mde/references/schema-reference.md) |
| Layouts, icônes & outils MCP | [layouts-and-mcp.md](file:///d:/CODAGE/motion_dising/skills/mde/references/layouts-and-mcp.md) |
| Rendu adaptatif, contact sheet & QA | [rendering-and-qa.md](file:///d:/CODAGE/motion_dising/skills/mde/references/rendering-and-qa.md) |

## Exigences Documentaires MDE v7.1 (Zéro Régression & True 3D)
1. **Séparation stricte `narration` / `visualDirection`** : le champ `voiceover`/`narration` ne contient jamais de didascalies.
2. **Audio-First Mot-à-Mot (`audio-blueprint.words.json`)** : chaque événement visuel s'ancre sur `atWord` / `atSec` mesurés sur la vraie voix (`<= 80 ms`).
3. **Purge des clips pollués (`MDE_RESOURCE_DIRTY_BROADCAST_CLIP`)** : interdiction absolue d'utiliser des découpes brutes watermarkées ou *talking heads* ; résoudre des assets propres via `scripts/resolve-clean-media.mjs`.
4. **Espace 3D Continu (`spatial-world`)** : caméra spline Catmull-Rom 6-DOF, 3+ plans de profondeur avec flou DOF, transitions spatiales motivées (`portal-zoom-through`, `camera-whip-glide`, `svg-morph-bridge`, `iris-shape-wipe`).
5. **Zéro plan mort `> 3,0 s` & `strictMotionRules`** : zéro easing `linear`, zéro recyclage de layout `> 2` fois, zéro pantin `editorial-svg` rigide, zéro `?` ou `%` orphelin (`formatFrenchTypography`).
6. **Contraste WCAG & Zéro Hex en dur** : utiliser les rôles de `tokens.mde.json`.
7. **Sync Catalogue** : après toute modification de `LayoutRegistry`, lancez `npm run docs:sync` (vérifié via `npm run docs:check`).

## Routage progressif — Sous-skills spécialisées
| Discipline | Nom du skill | Chemin |
|---|---|---|
| Composition & Safe Zones | `mde-composition` | `skills/mde/composition/SKILL.md` |
| Animation, physique & timing | `mde-animation` | `skills/mde/animation/SKILL.md` |
| Vecteurs, icônes & code | `mde-vector-design` | `skills/mde/vector-design/SKILL.md` |
| Narration & rythme | `mde-storytelling` | `skills/mde/storytelling/SKILL.md` |
| QA pré-rendu & audit MP4 | `mde-quality-control` | `skills/mde/quality-control/SKILL.md` |

## Règle d'or
> Le brief gagne toujours : l'identité artistique passe par `tokens.mde.json` et `vision.mde.json` (jamais en modifiant le code `.ts` du moteur).
