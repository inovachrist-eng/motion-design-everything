# Refonte du skill MDE — phase 4, rangement

Date : 2026-12-27.

| Sujet | Avant | Maintenant |
| --- | --- | --- |
| Bruitages du rendu | Dans le skill tiers `media-use` | `packages/mde-render/sfx`, avec leurs crédits |
| Recherche de Chrome | Une adresse Windows recopiée dans quatre scripts, une liste dans le moteur v9 | Une seule fonction, `packages/mde-stage/src/node/chrome.ts` |
| Liens de la documentation | 27 liens vers le disque `D:` | Relatifs ; un test refuse les autres |
| Détection du skill | Aucune | Le guide lui-même dans `.agents/skills/mde`, et un renvoi court dans `.claude/skills/mde` |
| Dossier des skills | `skills/` et `.agents/skills` | `.agents/skills` seulement |
| `llms.txt` et `docs/SKILLS_SPECIFICATION.md` | Décrivaient des skills supprimés | Réécrits |
| Chargeur de skills du MCP | Dépendait du dossier de lancement | Trouve le dépôt seul |

## Reste ouvert

- `media-use` n'est plus utilisé par le moteur. Son retrait était prévu en phase 1 ; il attend l'accord de l'auteur.
- Licence Pixabay : l'usage dans un film est permis, la redistribution des sons seuls dans un dépôt public reste à vérifier.
