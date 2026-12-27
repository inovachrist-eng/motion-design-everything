# MDE v8 — Audit des skills et prompts

Date : 2026-12-26. Périmètre : `skills/` (20 entrées au registre), 4 skills de `.agents/skills/`, `llms.txt`, chargeur MCP, et les messages du validateur, qui agissent comme un prompt. Les skills tiers (`hyperframes`, `impeccable`, `media-use`, `reverse-any-video`) n'ont pas été relus.

## 1. Conclusion

- **La dérive 3D est écrite noir sur blanc** dans trois skills, puis rendue obligatoire par le validateur.
- **Le diaporama vient d'un vide** : aucun skill n'explique comment passer d'une phrase à un choix visuel, ni comment relier deux scènes.
- **Les consignes se contredisent**, donc l'agent suit la seule qui bloque : le validateur.

## 2. Ce qui a produit le tout-3D

| Source | Consigne | Effet |
|---|---|---|
| `.agents/skills/motion-design-everything/SKILL.md:23` | Privilégier la scène WebGL continue `spatial-world` plutôt que des diapositives HTML | La 3D devient le support par défaut |
| `.agents/skills/motion-design-everything/SKILL.md:25` | `maxLayoutReuse <= 2` | 2D épuisée en quelques minutes |
| `.agents/skills/motion-pacing-director/SKILL.md:12` | Un événement toutes les 1,5 à 3 s, « waypoint caméra 6-DOF » en premier exemple | Oscillation ±1,6° toutes les 2,2 s |
| `.agents/skills/motion-pacing-director/SKILL.md:14` | Remplacer tout `editorial-svg` par `spatial-world`, dataviz ou spectre 3D | Disparition des personnages |
| `skills/mde/SKILL.md:24` | « Espace 3D continu » listé comme exigence documentaire | Applicable à tout documentaire |
| `skills/mde/SKILL.md:23` | Interdiction des *talking heads* et découpes filigranées, sans quota de médias réels | 0 % de vidéo |
| `packages/artistique/src/spatial-world-3d.ts:1256` | `whenToUse` : support narratif principal des documentaires | Relayé par la découverte de layouts |
| `packages/artistique/src/validator-v7.ts:1206` | Attendu : « spatial-world OR verified .riv actor » | Sans `.riv`, une seule issue |

**Enchaînement** : layouts 2D plafonnés → personnages bannis → clips refusés → `spatial-world` seul restant, sans plafond → mouvement caméra gratuit accepté comme rythme.

## 3. Ce qui a produit le diaporama v5

| Manque | Constat |
|---|---|
| Traduction phrase → image | `mde-storytelling` tient en 5 règles, surtout des interdits |
| Continuité entre scènes | `editorial-tech-motion:12` parle de « canevas infini », mais le moteur n'offre que des coupes et des fondus. Consigne inapplicable. |
| Durée par intention | Beats de 3–8 s demandés ; les scènes v5 durent 14,8 s en moyenne et **les 52 dépassent** la limite de 3 s sans événement |
| Sortie des éléments | Aucun skill n'en parle |
| Choix d'un clip | Aucune consigne de vérification du contenu ni de point d'entrée |

## 4. Contradictions

| Sujet | Version A | Version B |
|---|---|---|
| 3D | `motion-pacing-director:14` : remplacer par `spatial-world` | `motion-pacing-director:28`, même fichier : seulement `isometric-voxel` ou couches Z |
| Fond blanc | `motion-art-direction:8` : `#FFFFFF` par défaut | `editorial-tech-motion:18` : jamais `#FFFFFF` |
| Bleu | `motion-art-direction:8` : accent `#2563EB` | `motion-qa-auditor:13` : `#2563EB` = erreur bloquante |
| Rythme | `mde-storytelling:11` : 3–8 s | `motion-pacing-director:11` : 3 s maximum |
| Répétition | `documentary-director:15` : jamais deux fois de suite | `motion-design-everything:25` : deux fois au total |
| Moteur | `remotion-engineering`, `storyboard-architect` : Remotion, 45–90 frames | Moteur réel : HTML + CDP. Remotion n'est pas utilisé. |
| Personnages | `mde-vector-design:14` : utiliser le rig SVG | `motion-design-everything:24` : l'interdire |
| Version | `schema-reference.md` enseigne `mde/v5` avec `id` | Le validateur v7 refuse `id` |

## 5. Problèmes de structure

- **SK-01 (P0)** — Deux arborescences concurrentes. Le registre MCP ne liste pas les skills de `.agents/skills`, alors que ce sont eux qui portent la dérive 3D. Selon le client, l'agent reçoit une doctrine différente.
- **SK-02 (P1)** — Aucune source unique : règles recopiées dans `skills/mde`, `.agents/skills`, `llms.txt`, les manifestes et le validateur.
- **SK-03 (P1)** — `skills/mde/SKILL.md` contient des liens absolus `file:///d:/CODAGE/...`, cassés ailleurs.
- **SK-04 (P1)** — Le catalogue généré omet `spatial-world`, donc sa part et ses limites n'y figurent pas.
- **SK-05 (P1)** — Aucun skill Rive.
- **SK-06 (P2)** — Dix skills de 9 lignes décrivent, pour la plupart, un système antérieur.
- **SK-07 (P1)** — La QA vérifie des codes et des formats, jamais « cette image explique-t-elle cette phrase ? ».

## 6. Décision par skill

| Skill | Décision |
|---|---|
| `motion-design-everything`, `motion-pacing-director` | Remplacer par `mde-documentary-director` et `mde-spatial-choreographer` |
| `motion-qa-auditor`, `mde-quality-control`, `video-quality-control` | Fusionner dans `mde-visual-auditor-repair` |
| `documentary-director`, `mde-storytelling`, `storyboard-architect` | Fusionner dans `mde-documentary-director` ; garder recherche préalable et arc en actes |
| `mde-composition`, `mde-animation`, `three-dimensional-motion`, `motion-animation` | Fusionner dans `mde-spatial-choreographer` ; garder `f(t)` et zones de sécurité |
| `mde-vector-design` | Garder icônes et connecteurs en référence ; retirer la partie personnages |
| — | Créer `mde-rive-character-director`, **seulement quand un `.riv` existe** |
| `editorial-tech-motion` | Garder comme style optionnel, sans règles globales |
| `mde` | Garder comme point d'entrée court |
| `remotion-engineering`, `motion-art-direction`, `artistique-sdk`, `motion-studio-workflow` | Archiver |
| `component-intelligence`, `project-analysis`, `performance-optimization`, `token-efficiency`, `documentation-maintenance` | Hors vidéo : sortir du parcours MDE |

## 7. Exigences pour le blueprint v8

1. Une règle chiffrée vit à un seul endroit, dans le linter ; le skill l'explique et y renvoie.
2. Un message d'erreur ne propose jamais un layout précis, il renvoie à la fonction cognitive.
3. Chaque règle est testée contre la v5 **et** la v6 : si la v6 passe, la règle est mauvaise.
4. Pas de consigne sans capacité réelle du moteur.
5. Une règle anti-monotonie se mesure sur l'image ou le temps d'écran, jamais sur un nom choisi par l'agent.
