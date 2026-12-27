# Mise en scène v9

`"$schema": "mde/v9"` garde tout le format v8 (voix, mots, plans, contrôles) et change le dessin : chaque idée a son décor en plusieurs plans, et on passe d'une idée à l'autre de huit façons. Un projet `mde/v8` reste dessiné exactement comme avant.

## Ce que l'auteur peut écrire

| Champ | Où | Effet |
| --- | --- | --- |
| `mood` | scène | `paper`, `night` ou `accent`. Sans lui, le moteur alterne |
| `decor` | scène | Photo du projet teintée, derrière le contenu : silhouette détourée, ou photo entière |
| `enter` | scène | `slide`, `rise`, `dive`, `card`, `doors`, `window`, `sheet`, `page`. Sans lui, le moteur choisit |
| `mark` | texte | Mots du titre soulignés au marqueur |
| `icon`, `art` | titre, chiffre | Grand objet en volume à côté, à gauche ou à droite |
| `plans` | média | Dossier des plans découpés : la photo prend de la profondeur |

Aucune coordonnée, aucun angle, aucune couleur : tout cela reste au moteur.

## Contrôles ajoutés

| Code | Refuse |
| --- | --- |
| `MDE9_STAGING_IN_V8` | Un champ v9 dans un projet v8 |
| `MDE9_DECOR_UNKNOWN` | Un décor sans silhouette détourée |
| `MDE9_PLANS_OUTDATED` | Des plans découpés dans une autre version de la photo |
| `MDE9_LINT_REPEATED_TRANSITION` | Trois fois la même transition de suite, ou plus de 35 % du film |

## Par le MCP

| Outil | Rôle |
| --- | --- |
| `film_elements` | Liste ce que le moteur sait montrer |
| `film_check` | Contrôle le projet |
| `film_preview` | Renvoie une image par scène, en planches |
| `film_render` | Lance le rendu, avec tous les contrôles |
| `film_status`, `film_cancel` | Suit ou arrête le rendu |

`.mcp.json` déclare le serveur pour Claude Code. En terminal : `node apps/mcp-server/call.mjs film_check '{"project_path":"…"}'`.

## Fichiers

- `packages/mde-core/src/staging.ts` : ambiances et choix des transitions.
- `packages/mde-stage/src/depth.ts` : décors, passages, rideau de chapitre.
- `packages/mde-stage/src/solids.ts` : objets en volume.
- `apps/mcp-server/src/film-tools.ts` : outils du MCP.

La découpe des photos en plans se fait aujourd'hui à la main, par un tracé pour chaque photo.

## Beaucoup d'images réelles

Un titre, un chiffre ou une légende se pose directement sur une photo ou une vidéo plein écran (`kind: "photo"` ou `"clip"`, `place: "full"`). Un schéma prend une photo entière en `decor`. Le crédit de chaque image s'affiche tant qu'elle est à l'écran.
