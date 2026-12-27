# MDE v8 — Étape 1 : audit forensique

- Date : 2026-12-26. Base : `main` @ `bcc840f`, **plus 79 entrées non committées** (tout le moteur v7/v7.1 est dans ce lot).
- Pièces : `entrainement/3/v4.1`, `v5`, `v6` (« La dette japonaise est-elle magique ? », 771,74 s).
- Aucun code du moteur n'a été modifié.
- Niveaux de preuve : **[R]** reproduit par exécution, **[M]** mesuré sur les fichiers, **[L]** lu dans le code, **[I]** inféré.

## 1. Conclusion

1. **La v6 n'est pas une dérive de l'IA : c'est la sortie que le validateur exigeait.** `strictMotionRules` interdit de réutiliser un layout 2D plus de 2 fois, bannit les personnages SVG et conseille `spatial-world` à la place. `spatial-world` échappe au plafond parce qu'on y compte un nom de zone libre. Soumise à ces règles, la v5 récolte **64 erreurs** ; la v6 en a **0**. [R]
2. **Rive n'a jamais fonctionné.** Le dépôt ne contient aucun `.riv`, et le runtime échouerait au chargement même avec un fichier valide (`rive.load()` non attendu). Il n'y a rien à « restaurer » : c'est un chantier neuf. [R/L]
3. **Le badge central de la v5 est un bug d'animation, pas de mise en page.** GSAP écrase la translation SVG du groupe. Le correctif est petit, mais il touche tout élément SVG positionné par `transform`. [R]
4. **« Valide » ne dit presque rien de l'image.** Aucun contrôle ne porte sur ce qui est réellement affiché dans `spatial-world`.
5. **Le socle de rendu mérite d'être conservé** : capture déterministe, durées calculées en frames, cache par scène, dérive A/V de 0,03 s.

## 2. Pipeline réellement exécuté

```text
storyboard + vision + tokens (JSON)
 → validator-v7.ts (gate)                → resolver.ts (migration, $ref)
 → compiler.ts (1 page HTML par scène)   → Chrome CDP : seekTo(t) + 1 JPEG par frame
 → FFmpeg (1 MP4 par scène)              → lots de 16 scènes, xfade → mux avec l'audio maître
```

**Conséquence structurante : une scène = une page HTML = un MP4.** Rien ne survit d'une scène à l'autre. `sharedKey`, `lifecycle`, `exitMotion` et *magic move* ont zéro occurrence dans `packages/artistique/src`. [M] Le *Magic Move* v8 ne peut donc pas être ajouté au-dessus : il faut une unité de rendu plus large que la scène.

### Présent dans le code, absent du rendu

| Module | Annoncé | Réalité |
|---|---|---|
| `ir.ts` | IR frame-exact | Importé seulement par `planner.ts`, l'index et un test. Le renderer recalcule ses propres frames. |
| `planner.ts` | Segments + journal `--resume` | Jamais importé par le renderer. |
| `sdk.ts`, `live-patch.ts`, `patch.ts` | Édition atomique | Exportés, sans appelant dans le renderer. |
| `rive-actor.ts` | Runtime WASM réel | Jamais exécuté avec un `.riv`. |
| `crates/ms-mde-core` | Noyau du moteur | Un second validateur, appelé uniquement par `validate-mde.mjs`. Il n'est pas sur le chemin du rendu. |
| `packages/mde-native` | Pont NAPI | Lance un `.exe` avec `spawnSync` et un fichier temporaire. |
| `crates/ms-worker-host` | Moteur de rendu | Délègue à `render-artistique.mjs` si la scène le demande, sinon produit un aplat de couleur `lavfi`. |

## 3. Mesures comparées

| | v5 | v6 |
|---|---|---|
| Scènes | 52 | 15 (moyenne 51 s, max 76 s) |
| Layouts distincts | 17 | **1** |
| Vidéo réelle | 21,6 % du temps | **0 %** (12 plaques photo, 80,6 s cumulées) |
| Personnages | 16,3 % | 0 % |
| Primitives 3D | — | 118, dont **77 `monolith-tower` (65 %)** |
| Cartes de texte | — | 209, dont 196 `glass-dark` |
| Coordonnées écrites à la main | non | oui, storyboard de 519 Ko |
| Validateur actuel | échec (24 erreurs, clips absents) | **0 erreur**, 15 avertissements |

### Caméra et objets v6
- 345 waypoints sur 368 ont un roulis de ±1,6°. Le roulis s'inverse à **269 des 338** occasions (80 %). 276 intervalles valent exactement 2,2 s. [M]
- Durée de vie des objets 3D : médiane **13,8 s**, 105 sur 118 dépassent 10 s, 17 dépassent 20 s, maximum 30,6 s. [M]
- Centre de l'objet hors champ dans 18 % des échantillons objet × temps (pas de 0,25 s). [M]
- Texte secondaire (*kicker*) sous 14 px effectifs dans **54 %** des échantillons. [M]
- Débordement horizontal estimé sur 25 échantillons sur 2 139, répartis dans 11 scènes sur 15 (largeur de texte approchée). [M]

Images : [v6, 345–373 s puis 762–768 s](evidence/v6-frames-345s-768s.jpg). Trois cubes bleus illustrent « Peu critiques », « Pas de syndicats forts », « Aucune remise en cause », « Le sujet ne fâche pas ».

### Écarts avec le diagnostic du brief
- « Objets plantés 20–30 s » : vrai pour 17 sur 118. Le cas courant est 10 à 18 s, ce qui reste trop long.
- « Monolithe devant l'objectif » : sur les images extraites, le bloqueur est surtout un **pilier de décor que le moteur ajoute seul** et qui n'existe pas dans le storyboard (V6-05). Corriger le storyboard n'aurait rien changé.
- « Vrais médias de la v5 » : ce sont des découpes de la vidéo *Les Échos*, logo compris (MED-01).
- « Synchronisation sur les mots » : vérifiée mot à mot sur les 30 premières secondes seulement (AUD-01).

## 4. Registre des problèmes

Gravité : **P0** bloque la v8, **P1** défaut visible ou fiabilité, **P2** dette.

### Gouvernance : l'origine de la v6

| ID | Grav. | Fichier:ligne | Cause racine | Impact | Fix proposé |
|---|---|---|---|---|---|
| GOV-01 | P0 | `packages/artistique/src/validator-v7.ts:1114` | Pour `spatial-world`, le plafond de réutilisation compte `zone.kind`, une chaîne libre que le moteur ne lit jamais. La v6 a 34 zones et **34 noms différents**. [M] | Tout-3D illimité, 2D plafonnée | Compter la part de temps par registre et la signature visuelle réelle |
| GOV-02 | P0 | `packages/artistique/src/validator-v7.ts:1216` | Plafond absolu de 2 usages par layout, quelle que soit la durée | Sanctionne 6 layouts de la v5 ; intenable sur 30–60 min | Règles de proportion et de consécutivité |
| GOV-03 | P0 | `packages/artistique/src/validator-v7.ts:1130` | Un waypoint caméra compte comme événement visuel | Une oscillation toutes les 2,2 s satisfait la règle « pas de plan figé > 3 s » | Exiger un changement de contenu ou une intention caméra |
| GOV-04 | P0 | `packages/artistique/src/validator-v7.ts:1206` | Le correctif suggéré pour un personnage SVG est `spatial-world` | Pousse l'agent vers la 3D | Suggestions par fonction cognitive |
| GOV-05 | P1 | `packages/artistique/src/validator-v7.ts:1240` | Clip jugé « sale » selon son chemin (`assets/clips`) ou un drapeau déclaré par l'auteur ; l'image n'est jamais regardée | Renommer un dossier suffit à passer | Manifeste : droits, filigrane, contenu constaté |
| GOV-06 | P1 | `packages/artistique/src/validator-v7.ts:884` | La simple présence d'`atWord` vaut ancrage ; aucune comparaison au blueprint | 7 cues v6 ont `atWord: "pilot"` et passent | Résoudre chaque ancre, sinon erreur |
| GOV-07 | P1 | `packages/artistique/src/validator-v7.ts:975` | Contrôles géométriques réservés à `scene.composition` | Aucun contrôle spatial sur les layouts du registre | Boîtes englobantes issues du DOM rendu |
| GOV-08 | P2 | `packages/artistique/src/validator-v7.ts:1098` | `forbidUnmotivatedCuts` déclaré, jamais évalué | Fausse garantie | Implémenter ou supprimer |

### Moteur 3D v6

| ID | Grav. | Fichier:ligne | Cause racine | Impact | Fix proposé |
|---|---|---|---|---|---|
| V6-01 | P0 | `packages/artistique/src/component-manifest.ts:557` | Une scène `spatial-world` peut durer 90 s et contenir tout le récit | Unité de montage perdue | 3D limitée à un plan court |
| V6-02 | P0 | `packages/artistique/src/spatial-world-3d.ts:28` | L'auteur fournit `eye`, `target`, `position` en coordonnées brutes | Caméra et cadrage écrits à l'aveugle | `cameraIntent` résolu par le moteur |
| V6-03 | P1 | `packages/artistique/src/spatial-world-3d.ts:928` | À `exitSec + 0,5`, l'objet cesse d'être dessiné : aucune animation de sortie | Disparition sèche, d'où la tendance à prolonger les objets | `lifecycle` + `exitMotion` |
| V6-04 | P1 | `packages/artistique/src/spatial-world-3d.ts:1231` | Le recadrage utilise la largeur **non mise à l'échelle**, puis applique `scale` (jusqu'à 3,5) | Texte coupé (« Démograp… ») | Recadrer après échelle, plafonner l'échelle |
| V6-05 | P1 | `packages/artistique/src/spatial-world-3d.ts:731` | 32 piliers placés par bruit autour de la *cible*, sans tenir compte de l'œil | Pilier devant l'objectif | Supprimer |
| V6-06 | P1 | `packages/artistique/src/spatial-world-3d.ts:927` | Volumes sans axe, échelle ni valeur ; aucun test d'occlusion | 3D muette à la place des graphiques | Interdire comme substitut de donnée |

### Moteur 2D et montage v5

| ID | Grav. | Fichier:ligne | Cause racine | Impact | Fix proposé |
|---|---|---|---|---|---|
| V5-01 | P0 | `packages/artistique/src/compiler.ts:957` | Un cue `reveal` applique `y: 20 → 0` à un `<g transform="translate(690,260)">` : la translation verticale est effacée. [R] | Badge projeté sur le label du haut et coupé ([preuve](evidence/v5-closed-circuit-reveal-vs-focus.png) : `reveal` à gauche, `focus` à droite) | Animer un groupe interne, jamais le groupe positionné |
| V5-02 | P1 | `packages/artistique/src/metaphor-diagram.ts:80` | Labels haut et bas calculés à y ≈ 0 et 520 dans un `viewBox` de 520, conteneur en `overflow-hidden`. [R] | « Report » et « Gel » coupés, même sans V5-01 | Réserver la place des labels |
| V5-03 | P1 | `packages/artistique/src/vector-story.ts:526` | En boucle, le clip ne repart qu'après `durée + 4 s` | Jusqu'à 4 s d'image figée, puis saut | Boucle réelle, ou interdire le dépassement |
| V5-04 | P1 | `scripts/slice-broll.mjs` | Les 12 clips démarrent à `trimStart: 0` et peuvent contenir le plan suivant | « Sony · 1989 » montre un caméscope, puis un visage en studio | Découpe sur changements de plan + description du contenu |
| V5-05 | P0 | `packages/artistique/src/compiler.ts:754` | Une page HTML par scène ; seules transitions : `xfade` et coupes (22 `dissolve`, 22 `cut` sur 52) | Effet diaporama | Plateau continu par séquence |
| V5-06 | P1 | `packages/artistique/src/vector-story.ts:296` | Personnages SVG animés par quelques rotations procédurales | Raideur | Rive, sous réserve de RIV-04 |

### Rive

| ID | Grav. | Fichier:ligne | Cause racine | Impact | Fix proposé |
|---|---|---|---|---|---|
| RIV-01 | P0 | `packages/artistique/src/rive-actor.ts:109` | `rive.load()` renvoie une `Promise` (v2.61.0 installée) et n'est pas attendu | L'initialisation échoue, l'erreur est avalée (`:127`), le canvas reste vide | `await`, et échec bloquant |
| RIV-02 | P1 | `packages/artistique/src/rive-actor.ts:145` | `StateMachineInstance.reset()` n'existe pas dans l'API | Retour en arrière non déterministe | Recréer l'instance et rejouer |
| RIV-03 | P1 | `packages/artistique/src/rive-actor.ts:92` | `File` se libère par `unref()`, pas `delete()` | Fuite WASM | Séquence de libération testée |
| RIV-04 | **P0** | — | **Aucun `.riv` dans le dépôt.** [M] Un rig se construit dans l'éditeur Rive ; la chaîne actuelle ne sait pas en produire. | Le Pilier 3 n'a pas de matière première | Décision à prendre avant l'étape 2 (§ 6) |
| RIV-05 | P1 | `packages/artistique/src/rive-actor.ts:147` | Seuls `mouthOpen` et `isTalking` sont pilotés ; visème, pose et expression sont calculés dans une fonction de test | Pas de jeu d'acteur | Contrat d'inputs lu dans le `.riv` |

### Rendu et tenue en charge

| ID | Grav. | Fichier:ligne | Cause racine | Impact | Fix proposé |
|---|---|---|---|---|---|
| REN-01 | P0 | `scripts/render-artistique.mjs:312` | Purge du cache à **400 Mo au démarrage**, avant le calcul du plafond adaptatif (`:353`) | Reprendre un long rendu interrompu détruit des scènes déjà rendues | Purger après résolution, jamais les scènes du projet |
| REN-02 | P1 | `scripts/render-artistique.mjs:767` | `--resume` affiche un message ; aucun code n'écrit le journal | Reprise limitée au cache | Brancher un vrai journal |
| REN-03 | P1 | `scripts/render-artistique.mjs:1458` | Si `xfade` échoue, concaténation de secours sans alerte ni contrôle du résultat | Dérive possible, invisible | Échec bloquant |
| REN-04 | P2 | `scripts/render-artistique.mjs:88` | `vbatch-*` exclu de la purge | 1,1 Go accumulés (cache total 2,6 Go) | Inclure |
| REN-05 | P1 | `scripts/render-artistique.mjs:1060` | Une capture JPEG par frame ; la scène est l'unité de cache | Modifier un mot v6 refait jusqu'à 76 s | Segments courts |
| REN-06 | P2 | `packages/artistique/src/compiler.ts:749` | Polices chargées depuis Google Fonts | Rendu dépendant du réseau | Polices locales |

Vitesse : au plus 41 min pour 12 min 51 s, d'après les dates des fichiers v6, soit environ 3,2 fois la durée. **[I]** À ce rythme, 60 min demanderaient plus de 3 h. Machine relevée dans `checklist.md` : 2 cœurs, 7,9 Go de RAM.

### Audio, médias, qualité

| ID | Grav. | Fichier | Cause racine | Impact | Fix proposé |
|---|---|---|---|---|---|
| AUD-01 | P0 | `entrainement/3/v6/audio-blueprint.words.json` | 217 entrées, « word-level » sur 0–30 s, ancres de phrases posées à la main ensuite | *Beat* au mot impossible | Alignement forcé automatique |
| MED-01 | P0 | `entrainement/3/v5/storyboard.mde.json` | Clips extraits de la vidéo *Les Échos* (logo visible), puis supprimés du disque | **La v5 n'est plus rendable** ; problème de droits si diffusion | Banque de médias sous licence claire |
| MED-02 | P1 | `entrainement/3/v5/storyboard.mde.json` | Personnes réelles nommées, dessinées et citées | Risque éditorial | Vérifier chaque citation à l'écoute, ou narrateur fictif |
| QA-01 | P1 | `scripts/audit-mp4.mjs:157` | L'audit cherche flux, volume, silences et gels > 6,5 s, rien d'autre | La v6 obtient `issues: []` | QA d'image distincte |
| QA-02 | P1 | `packages/artistique/src/__tests__/v71-spatial-world-3d.test.ts:49` | Tests sur la présence de chaînes HTML et sur les maths | V5-01 et V6-04 invisibles | Tests sur images de référence |
| QA-03 | P2 | `packages/artistique/src/__tests__/v7-oxide-hybrid.test.ts:106` | Assertion de latence < 5 ms | Échoue machine chargée | Sortir du test unitaire |
| QA-04 | P2 | `scripts/build-motion-docs.mjs:14` | N'importe pas `spatial-world-3d.ts` | Catalogue à 29 layouts sans `spatial-world`, alors que `docs:check` répond `clean` | Importer l'index |
| RUST-01 | P2 | `crates/ms-mde-core/src/validator.rs` | Le « −98 % » compare deux travaux différents : le TypeScript sonde aussi disque et médias | Gain annoncé non démontré, règles en double | Un seul validateur fait autorité |
| GIT-01 | P1 | dépôt | Moteur v7/v7.1 non committé ; `entrainement/` ignoré par Git | Perte possible, pas de retour arrière | Committer avant le lot 0 |

## 5. État des tests

| Suite | Résultat |
|---|---|
| Vitest (`packages`, `apps/mcp-server`), 2 moitiés en parallèle | **123 / 124**. L'échec est QA-03 (33,9 ms contre 5 ms) ; relancé seul, le fichier passe 5 / 5. |
| `cargo test -p ms-mde-core` | 2 / 2, aucun test sur `timeline.rs` ni `validator.rs` eux-mêmes |
| `npm run docs:check` | `clean`, à tort (QA-04) |

Non fait : autres crates Rust, portail, dashboard, mesure de RAM, rendu complet, visionnage intégral des deux films (planches-contacts et images extraites seulement).

## 6. Conserver / Refactoriser / Remplacer / Supprimer

| Conserver | Refactoriser |
|---|---|
| `seekTo(t)` + capture CDP | `validator-v7.ts` : garder structure et diagnostics, remplacer les règles de mouvement |
| Calcul en frames, `overlapOutFrames` | `compiler.ts` : de la scène vers la séquence |
| Résolution et tokens en 3 fichiers | `render-artistique.mjs` (1 724 lignes) : découper |
| Layouts 2D éditoriaux et data | `metaphor-diagram.ts`, `vector-story.ts` : V5-01 à V5-04 |
| Format `chapters → sequences → scenes`, `content` | `ir.ts` : en faire la seule source du rendu |
| `physics.ts`, typographie française, contraste | `scene-graph.ts`, `camera.ts` : base possible du plateau 2.5D |
| Migrateur v2–v6 → v7 | `resolve-clean-media.mjs` : ajouter droits et contenu |

| Remplacer | Supprimer |
|---|---|
| `rive-actor.ts` | `strictMotionRules` actuel |
| `character-editorial-svg.ts`, une fois un rig validé | Piliers de décor, oscillation caméra |
| `spatial-world` comme scène → plan 3D court | `apps/render-worker` et `scene-library`, après vérification des usages |
| Validateurs doublés TS/Rust → un seul | Skills hérités (voir `SKILLS_AUDIT.md`) |

## 7. Décisions attendues avant l'étape 2

1. **Rive** : qui fournit le rig maître `.riv` ? Sans réponse, la v8 doit prévoir un registre « personnages » vide au départ.
2. **Médias** : quelle source autorisée remplace les extraits *Les Échos* ? L'objectif de 20–30 % en dépend.
3. **Rust** : aucun goulot mesuré ne le justifie, le temps part dans la capture d'images. À n'envisager que si le noyau devient l'unique validateur et compilateur.
