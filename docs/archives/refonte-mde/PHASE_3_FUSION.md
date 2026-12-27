# Refonte du skill MDE — phase 3, fusion

Date : 2026-12-27. Le nouveau skill est [mde](../../../.agents/skills/mde/SKILL.md). Les anciens ont été retirés le même jour, avec l'accord de l'auteur.

## Résultat du benchmark

Dix tâches, un agent neuf par tâche, deux juges qui ignorent la version. Détail : `benchmarks/results/`.

| Mesure | Anciens skills | Skill unique | Écart |
| --- | ---: | ---: | ---: |
| Tâches réussies | 10/10 | 10/10 | = |
| Note des films, sur 100 | 77,2 | 81,9 | +6 % |
| Scripts jetables par tâche | 1 | 0 | −100 % |
| Jetons par tâche | 163 468 | 104 016 | −36 % |
| Durée par tâche | 295 s | 290 s | −2 % |

## Limites

- Une seule passe par tâche, et des juges différents de ceux de la référence. Les gros gains viennent des tâches 01 (+18,5) et 07 (+18,5). Six autres tâches montent de 0,5 à 5,5 points, la 10 baisse de 4,5.
- Tous les films neufs utilisent la page sur mesure. **La partie « film à voix » (`mde/v9`), faite pour les longs documentaires, n'est donc pas mesurée ici** : seul son exemple est contrôlé par les tests.
- La tâche 06 prend deux fois plus de temps qu'avant.
- La tâche 01 a été refaite : son premier essai avait révélé un défaut du contrôle des imports, corrigé avant les dix mesures.
- Défauts qui restent : graduations, crédits et petits textes encore justes pour un téléphone.

## Corrigé dans le moteur

- Une page de scène en erreur arrête le rendu, au lieu de donner une image vide.
- Les contrôles reconnaissent les données lues par une page.
- `sfx: false` coupe vraiment les bruitages. Corrigé **après** les mesures ; vérifié sur un rendu.
- Reste à corriger : une coupe de durée 0 est encore fondue sur 0,18 s, selon l'essai 02.

## Skills retirés

Tous restent dans l'étiquette Git `v9`. Pour en reprendre un : `git checkout v9 -- <chemin>`. Huit médias qui n'étaient pas dans Git sont archivés hors du dépôt.

| Groupe | Skills |
| --- | --- |
| Fondus dans `mde` | `mde-composition`, `mde-animation`, `mde-vector-design`, `mde-storytelling`, `mde-quality-control`, `documentary-director`, `storyboard-architect`, `video-quality-control`, `motion-qa-auditor`, `motion-pacing-director`, `motion-design-everything`, `editorial-tech-motion` |
| Dépassés par le moteur | `motion-animation`, `motion-art-direction`, `three-dimensional-motion`, `remotion-engineering`, `motion-studio-workflow` |
| D'un autre moteur | `hyperframes`, `hyperframes-docs` (129 Mo), `reverse-any-video` |

S'y ajoutent quatre anciennes fiches de `skills/mde/references` : `architecture`, `layouts-and-mcp`, `rendering-and-qa`, `schema-reference`.
Le registre des skills, son test et `CREDITS.md` ont été ajustés en même temps.

**Gardés :** `artistique-sdk` (ancien moteur), `impeccable` (portail), `media-use` (ses sons servent au rendu), et `component-intelligence`, `project-analysis`, `performance-optimization`, `token-efficiency`, `documentation-maintenance`, qui concernent le logiciel Motion Studio.
