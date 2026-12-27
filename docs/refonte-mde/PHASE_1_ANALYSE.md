# Refonte du skill MDE — phase 1, analyse

Date : 2026-12-27. Point de départ : tag `v9`. Aucun skill n'a été modifié.
Complète [l'audit des skills](../audit-v8/SKILLS_AUDIT.md) et [le plan v8](../architecture-v8/SKILLS_V8_BLUEPRINT.md), écrits avant la v9 et jamais appliqués.

## 1. Constats principaux

1. **Les skills actuels ne décrivent pas la v9.** Ils enseignent les formats v5 à v7. Aucun ne cite `film_check`, `film_preview` ni `film_render`.
2. **Certains poussent encore au tout-3D** : `motion-design-everything`, `motion-pacing-director` et `skills/mde/SKILL.md`.
3. **Claude Code ne détecte pas le skill MDE.** Il lit `.claude/skills/`, qui n'existe pas ici. `skills/` n'est lu que par notre serveur MCP.
4. **La règle contredit la réussite.** Le profil `documentary.no-actor` demande 25 à 40 % de médias ; la v9 en a 63 %. Cela ne donne qu'un avertissement, mais la règle est à revoir.
5. **Le son dépend d'un skill tiers.** `packages/mde-render/src/audio.ts` lit ses bruitages dans `.agents/skills/media-use/`. Supprimer ce dossier casserait le rendu.

## 2. La méthode v9

Mesuré sur `project.mde8.json` : 5 actes, 12 séquences, 131 scènes, 194 beats, 82 médias déclarés et tous utilisés.

| Étape | Décision prise | Contrôle |
| --- | --- | --- |
| 1. Voix | L'audio fixe le temps ; alignement mot à mot | Mots douteux corrigés, puis réécoutés |
| 2. Découpage | Actes, séquences, scènes, beats ; une idée par scène ; `say` recopié mot pour mot | `film_check` |
| 3. Fonction | Chaque beat a un rôle : chiffre, comparaison, contexte, mécanisme… | Règles documentaires |
| 4. Image | Une vraie image par scène : plein écran, tirage à côté du titre, ou teintée derrière un schéma | Liste des scènes sans image |
| 5. Médias | Recherche, tri à l'œil sur planche, licence, recadrage, 24 images/s | Fiche `.media.json` par fichier |
| 6. Mise en scène | Ambiance, décor, mots soulignés ; le moteur choisit les passages | Trois fois la même transition refusées |
| 7. Aperçu | Une image par scène, **regardée** ; seules les scènes faibles sont refaites | `film_preview` avec `scenes` |
| 8. Rendu | Par morceaux, avec reprise | Contrôle des images pendant le rendu |
| 9. Livraison | Audit du fichier, images prélevées, copies légères | `audit-mp4 --deep` |

**Ce que seul le regard a trouvé** : crédits cachés derrière les décors, titre posé sur un visage, écran de cryptomonnaie pour illustrer les taux japonais, images trop répétées. `film_check` annonçait zéro erreur.

**Ce que les contrôles ont trouvé** : vidéos plus courtes que leur scène, trois compositions identiques de suite, objet hors du cadre.

## 3. D'où viennent les scripts en trop

16 scripts Python, 1 760 lignes, pour la v8 et la v9. Chacun comble un outil manquant.

| Scripts | Lignes | Besoin réel | Où le ranger |
| --- | ---: | --- | --- |
| `make-film.py` (v8, v9, copie d'avant les photos) | 1 275 | Écrire 194 beats sans recopier le JSON ni le texte à la main | Outil d'écriture court dans `mde-core`, exposé par le MCP |
| `make-corrections.py`, `second-listen.py` | 92 | Corriger et réécouter les mots | Étendre `align-narration.py` |
| `chercher`, `categories`, `sous`, `videos`, `choix` | 178 | Chercher et trier des médias libres | Étendre `search-stock-media.mjs` (phase 5) |
| `telecharger` | 29 | Télécharger avec limites, attentes et licence | Outil MCP de la phase 5 |
| `preparer`, `photos-choisies`, `make-plans` | 159 | Recadrer, teinter, couper, écrire la fiche | Un outil unique de préparation des médias |
| `planche`, `galerie` | 27 | Voir les candidats d'un coup | Étendre `contact-sheet.mjs` |

Les copies légères ont été faites à la main avec FFmpeg : même remède, un outil de livraison.

## 4. Gestion des fichiers : ce qui n'allait pas

- `v9-film` pèse 3,2 Go : 1,5 Go de films finis en quatre versions, 0,9 Go de médias préparés, 0,8 Go d'originaux.
- Trois dossiers d'aperçu, des journaux et des JSON intermédiaires sans règle de nettoyage.
- Des versions gardées par renommage (`-avant-photos`).
- `.media-cache/mde8` pèse 4,3 Go. Ce sont des morceaux de rendu, que le moteur sait refaire.

## 5. Décision par skill

### Écrits pour MDE

| Skill | Décision | Ce qu'on garde, et où |
| --- | --- | --- |
| `mde` | Réécrire | Le rôle de point d'entrée |
| `mde-composition` | Fusionner | Marges de sécurité, contraste → mise en scène |
| `mde-animation` | Fusionner | Image calculable à tout instant → mise en scène |
| `mde-vector-design` | Fusionner | Logos sans boîte, traits accrochés → mise en scène |
| `mde-storytelling` | Fusionner | Pas de remplissage, densité de la voix → récit |
| `mde-quality-control` | Fusionner | Regarder avant de rendre → qualité |
| `motion-qa-auditor`, `video-quality-control` | Fusionner | Audit du fichier final → qualité |
| `documentary-director`, `storyboard-architect` | Fusionner | Recherche d'abord, arc en actes → récit |
| `motion-pacing-director` | Fusionner puis jeter | Alternance calme / dense ; pas la 3D |
| `motion-design-everything` | Fusionner puis jeter | « Le brief gagne » ; pas la 3D |
| `editorial-tech-motion` | Garder comme style | Style facultatif |
| `three-dimensional-motion`, `motion-animation`, `motion-art-direction` | Jeter | Déjà couvert ou contredit par le moteur |
| `remotion-engineering` | Jeter | Remotion n'est pas utilisé |
| `artistique-sdk` | Garder pour l'instant | Seul guide de l'ancien moteur, encore utile au code et aux sites |
| `motion-studio-workflow` | Jeter | Remplacé par la méthode v9 |
| `component-intelligence`, `project-analysis`, `performance-optimization`, `token-efficiency`, `documentation-maintenance` | Sortir de MDE | Concernent le logiciel Motion Studio, pas les films |

### Venus d'ailleurs

| Skill | Taille | Licence | Décision |
| --- | ---: | --- | --- |
| `hyperframes` | 2 Mo | Apache-2.0 | Reprendre des idées de `review.md`, `motion.md` et `story.md`, puis retirer |
| `hyperframes-docs` | 129 Mo, 1 435 fichiers | Apache-2.0 | Retirer : documente un autre moteur |
| `media-use` | 3 Mo | Apache-2.0 ; sons sous licence Pixabay | Déplacer les sons utilisés, puis retirer |
| `reverse-any-video` | < 1 Mo | Apache-2.0 | Retirer : service payant d'un autre moteur |
| `impeccable` | 3 Mo | Apache-2.0 | Garder : sert au portail et à `.codex/hooks.json`, pas aux films |

Reprendre une idée en la réécrivant est permis. Copier un passage oblige à garder la licence et à signaler la modification. Chaque reprise ira dans `CREDITS.md`.
Les sons Pixabay peuvent servir dans un film. Leur redistribution comme fichiers seuls dans un dépôt public est à vérifier avant la phase 3.

**Idées à reprendre d'HyperFrames** : décrire chaque image en une phrase, comme un inconnu ; noter un défaut avec son instant, sa cause et sa correction ; vérifier la lisibilité à la taille d'un téléphone ; ne jamais se donner une note sur dix.

## 6. Structure proposée

```text
skills/mde/
├── SKILL.md            point d'entrée, 150 lignes au plus : quand, étapes, règles
├── references/
│   ├── recit.md        découpage, fonctions, respiration
│   ├── mise-en-scene.md  placement, caméra, décors, passages
│   ├── medias.md       recherche, licence, tri, préparation
│   ├── qualite.md      contrôler, regarder, corriger
│   ├── fichiers.md     arborescence, noms, versions, nettoyage
│   └── format.md       généré depuis le code
├── styles/             styles facultatifs
└── exemples/           petits projets compilés par les tests
.claude/skills/mde/SKILL.md   pointeur court pour Claude Code
.agents/skills/mde/SKILL.md   pointeur court pour les autres agents
```

Un seul skill, et non quatre comme prévu par le plan v8 : tu veux un skill autonome, et l'agent n'a ainsi qu'une porte d'entrée. Les seuils chiffrés restent dans `documentary.rules.json`.

Pour chaque film :

```text
films/<nom>/
├── brief.md            demande, public, durée, décisions
├── film.json           le projet, seule source du film
├── voix/               audio, transcription, corrections
├── sources/            originaux téléchargés, avec leur fiche
├── medias/             fichiers préparés, refaits à partir des sources
├── sorties/            v01.mp4, v01.telephone.mp4…
└── tmp/                aperçus et journaux, effaçable à tout moment
```

Règles : aucun script dans un dossier de film ; versions numérotées ; `tmp/` vidé après livraison ; `medias/` et le cache reconstruits au besoin.

## 7. Points à trancher pour la phase 2

1. **Trois tâches du benchmark sortent du format v9.** Le site web en 3D, la comparaison de code et la scène libre n'ont pas d'objet dédié dans `film_elements`. Proposition : les garder et les noter telles quelles, pour que la référence montre ce manque.
2. **Les jetons consommés.** La commande `claude` n'est pas installée dans le terminal. La mesure devra passer par les sessions de l'application ; si elle n'y est pas lisible, `tokensUsed` vaudra `null`, avec la raison.
3. **La note visuelle.** Une IA qui note son propre travail n'est pas fiable. Proposition : une grille fixe, notée par une session neuve qui ignore la version, et toi en dernier recours.
