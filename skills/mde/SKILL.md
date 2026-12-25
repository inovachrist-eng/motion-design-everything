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
| Architecture 3 fichiers DI & couches | [architecture.md](file:///d:/CODAGE/motion_dising/skills/mde/references/architecture.md) |
| Schéma `.mde.json` v5 | [schema-reference.md](file:///d:/CODAGE/motion_dising/skills/mde/references/schema-reference.md) |
| Layouts, icônes & outils MCP | [layouts-and-mcp.md](file:///d:/CODAGE/motion_dising/skills/mde/references/layouts-and-mcp.md) |
| Rendu adaptatif, contact sheet & QA | [rendering-and-qa.md](file:///d:/CODAGE/motion_dising/skills/mde/references/rendering-and-qa.md) |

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
