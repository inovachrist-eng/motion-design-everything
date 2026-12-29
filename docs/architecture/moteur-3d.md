# Moteur 3D et 2,5D rapide

Branche de travail : `moteur/3d-rapide`. État : plan écrit le 27 décembre 2026, moteur écrit et branché aux films le 28.

## But

MDE se suffit à lui-même. Un film avec de la 3D ou de la 2,5D se fabrique vite, sur un petit PC, sans perdre en qualité.
Blender, Sketchfab ou un autre outil externe reste possible, jamais obligatoire.

## D'où l'on part, mesuré

Film « Dark in Nubia », 13 830 images en 1920×1080, sur un Core i5-7300U avec sa puce graphique HD 620 et 8 Go :

| Ce qui a été mesuré | Valeur |
| --- | --- |
| Temps par image | 385 ms environ |
| Temps total | un peu plus d'une heure et demie |
| Processeur occupé | la moitié d'un cœur sur quatre |
| FFmpeg | moins de 1 % |

Le processeur attend. La carte graphique calcule chaque point de l'image en avançant pas à pas dans la scène (« raymarching »), et recommence tout à l'image suivante. Godot, lui, dessine des triangles déjà prêts et garde ses ombres d'une image à l'autre.

**Cible** : 40 ms par image sur ce même PC, soit dix minutes pour ce film.

## Le chemin

```text
demande ──► scène commune (caméra, lumières, objets, plans de photo)
                 │
                 ├─ caméra presque fixe      ──► plans 2,5D        le plus rapide
                 ├─ caméra qui tourne         ──► triangles + ombres
                 └─ matière impossible autrement ► calcul point par point
                 │
                 ▼
        images dans la carte graphique ──► encodeur vidéo, sans passer par le JPEG
```

La personne et l'IA décrivent ce qu'elles veulent voir, jamais la technique : une photo en plans, un lieu avec `scene-3d`, ou un calcul point par point dans un composant à soi.

La scène commune est un fichier JSON lisible. Un modèle fait ailleurs y entre au format glTF, qu'il vienne de Blender, de Sketchfab ou d'un disque.

## Les lots

Un lot est fini quand le banc d'essai le prouve : plus rapide **et** aussi beau (voir « La règle de qualité »).

| Lot | Contenu | État |
| --- | --- | --- |
| 0 | Banc d'essai, comparaison A contre B | fait |
| 1 | Portail en direct, réglages de puissance, composants 3D prêts à l'emploi | fait |
| 2 | Calcul point par point allégé, pour `monde-3d` qui reste dans l'atelier | fait en partie : le vide est traversé en petit |
| 3 | Triangles et ombres | fait, directement dans le moteur Rust et non dans la page |
| 4 | Décors presque fixes changés en plans 2,5D, tout seuls | pas fait : à 36 ms par image, le besoin a presque disparu |
| 5 | Images données directement à l'encodeur, sans JPEG | fait pour `scene-3d` |
| 6 | Moteur Rust (`crates/ms-scene`), avec `wgpu` | fait |
| 7 | Import glTF | fait ; passerelles Blender : pas faites, un `.glb` suffit |

## Le moteur Rust

`crates/ms-scene` donne un programme, `moteur-3d`. Un film s'en sert par le composant `scene-3d` ; la page [scene-3d.md](../../.agents/skills/mde/references/scene-3d.md) du skill dit tout ce qu'une scène accepte.

```bash
cargo build --release -p ms-scene
target/release/moteur-3d --lieu temple --vers temple.mp4 --duree 4     # essayer sans film
target/release/moteur-3d --help
```

### Comment une image se fait

1. `scene.rs` lit le JSON, le complète par son lieu, refuse ce qui est faux, et place chaque chose à la seconde demandée.
2. `rendu/` garde ce que la caméra voit, le plus proche d'abord, et dessine d'un coup les objets répétés : ombres du soleil en trois distances, ombre de la première lampe, reflet du sol, creux assombris, lumière, brume, ciel, halo, grain.
3. La carte pose par-dessus l'image de la page (titres, dessins), puis change les couleurs en couleurs de vidéo (NV12).
4. L'image part vers FFmpeg par un fil à part. Trois images sont en route à la fois : la carte et l'encodeur travaillent en même temps.

`scripts/render-artistique.mjs` garde un seul moteur ouvert pour tout le film (`packages/artistique/src/moteur-3d.ts`). La page dit une fois quelles images changent ; seules celles-là sont photographiées. La mémoire d'une scène dépend du programme et des fichiers qu'elle ouvre.

### Comment le code est rangé

Rust n'a pas d'héritage : un objet est une structure, et un comportement commun est un trait.

| Fichier | Rôle | Pour ajouter |
| --- | --- | --- |
| `formes.rs` | les formes, une ligne par forme dans `FORMES` | une forme : une ligne et une fonction |
| `matiere.rs` | les matières | une matière : une ligne ; un nouvel aspect : un genre dans `scene.wgsl` |
| `nuee.rs` | points, traits, voiles | une forme : son nom, et sa fonction dans `nuee.wgsl` |
| `rendu/passes.rs` | les étapes d'une image, chacune un objet qui suit le trait `Etape` | un effet : un objet, ajouté à la liste `ETAPES` |
| `rendu/noyau.rs` | les programmes de la carte, gardés d'une scène à l'autre | |
| `encodeur.rs` | les images vers FFmpeg | |
| `service.rs` | les ordres reçus de Node, un par ligne | un ordre : une valeur de `Ordre` |

Une étape dit quand elle se fait : à chaque part d'une image floue, ou seulement à la première ou à la dernière.

Le compilateur récent de Microsoft prépare une scène en 1 s au lieu de 4 à 7. Il est cherché à côté du programme, puis dans le kit Windows, Edge et Chrome. `MDE_3D_DXC` en donne un autre. Sans lui, tout marche, plus lentement.

### Partout

Direct3D 12 sous Windows, Vulkan sous Linux, Metal sous Mac (jamais essayé). Sans carte graphique, Windows en imite une : c'est lent, mais juste.

| Niveau | Machine | Ce qui change |
| --- | --- | --- |
| `leger` | sans carte graphique | ombres plus petites, sans creux assombris |
| `normal` | puce intégrée comme la HD 620 | tout |
| `large` | carte dédiée | ombres et reflets plus fins |

`MDE_3D_NIVEAU` force un niveau, `MDE_3D_SANS_CARTE=1` se passe de la carte, `MDE_3D_CHRONO=1` dit le temps de chaque étape, `MDE_MOTEUR3D` donne un autre programme.

### Mesuré

L'ancien dessin (`reference`) contre le moteur, le 28 décembre 2026, même PC, une passe, une image 1920×1080 prête à encoder :

| Scène | Avant | Moteur | Écart |
| --- | --- | --- | --- |
| désert | 387 ms | 40 ms | −90 % |
| pyramides | 140 ms | 36 ms | −75 % |
| statue | 121 ms | 33 ms | −73 % |
| mer | 135 ms | 38 ms | −72 % |
| studio | 104 ms | 34 ms | −68 % |
| temple | 109 ms | 35 ms | −67 % |
| ville | 110 ms | 42 ms | −62 % |
| montagnes | 114 ms | 50 ms | −56 % |

Les images ne sont pas les mêmes points (ressemblance de 0,56 à 0,93) : elles ont été regardées côte à côte. La mémoire monte, de 223 à 724 Mo au plus.

Dans un vrai film il faut ajouter l'encodage et les titres : compter 50 à 75 ms par image, et 90 ms pour chaque image où un titre bouge.

### Face à Three.js

Mesuré le 28 décembre 2026 sur le petit PC (HD 620), 90 images en 1080p, un passage par valeur. Three.js 0.188 avec WebGL 2, dans Chrome ; « sortie directe » encode dans la page, sans titres par-dessus.

| Scène | Moteur avant | Moteur | Three.js, sortie directe | Three.js, photo de page |
|---|---:|---:|---:|---:|
| Studio : or, boule, socles | 5,0 s | 4,7 s | 6,5 s | 9,1 s |
| 2 000 boîtes | 6,4 s | 6,5 s | 7,4 s | 10,9 s |
| 300 000 points | 20,9 s | 8,1 s | 9,8 s | 12,7 s |

Le temps est celui de la vidéo finie, démarrage compris. Le dessin seul reste plus rapide dans Three.js sur les deux premières scènes (12 et 22 ms contre 30 et 32 ms) ; il est égal sur les points (55 ms). Les deux mesures ne contiennent pas la même chose : celle du moteur comprend le retour de l'image vers le processeur.

Sur un vrai film avec beaucoup de mouvement, c'est l'inverse : 92 s contre 69 s. Le flou de mouvement redessine tout jusqu'à dix fois. Mesures et suite : [plan-moteur.md](plan-moteur.md).

Ce qui a compté :

- Un point est calculé une fois, puis lu par ses quatre coins, au lieu de huit calculs. Il se dessine après l'image lissée, sans quatre échantillons par pixel, sauf si la scène a du verre ou un voile.
- Une image d'avance suffit : avec trois, le pilote bloque par à-coups jusqu'à 80 ms et rien ne va plus vite.
- Le tour d'un tube suit celui du point d'avant. Repris de zéro, il pivotait d'un coup : c'étaient les coutures de l'anneau.
- Une surface mate ne cherche pas les lampes du studio dans son reflet.
- Vulkan arrête toujours le programme sur ce pilote Intel : Direct3D 12 reste le choix sous Windows.

### Ce qu'il ne fait pas

- L'éclairage de studio (`reflets`) coûte de 40 à 250 ms par image selon ce qui bouge de près, contre 40 pour un lieu.
- Pas de texte en volume, pas d'eau qui coule, pas de fumée, pas de tissu.
- Les personnes sont des silhouettes : de loin ou de dos.
- Un modèle `.glb` arrive sans ses animations.
- Une `scene-3d` par scène, toujours au fond.
- Linux demande un pilote Vulkan (`mesa-vulkan-drivers`).

## La règle de qualité

Le banc dessine la même scène avec A (la référence) et B (le candidat), au même instant, puis compare les deux images.

| Verdict | Condition |
| --- | --- |
| Gagné | B est plus rapide de 5 % au moins, et la ressemblance (SSIM) est de 0,97 au moins sur chaque scène |
| À regarder | B est plus rapide, mais une scène change d'aspect : une personne ou l'orchestrateur compare les images |
| Refusé | B est plus lent, ou une image est vide |

Une technique différente ne donne jamais les mêmes points. « À regarder » n'est donc pas un échec : c'est la planche A | B qui décide.

## Premiers gains mesurés, dans la page

Traverser d'abord le vide en petit (variante `allege`), sur le PC de référence, le 27 et 28 décembre 2026. Une image = dessin et capture.

| Scène | Avant | Après | Écart | Ressemblance |
| --- | --- | --- | --- | --- |
| pyramides | 197 ms | 96 ms | −51 % | 0,979 |
| mer | 206 ms | 135 ms | −35 % | 0,976 |
| plans | 92 ms | 61 ms | −33 % | 0,999 |
| désert | 524 ms | 368 ms | −30 % | 0,947, à regarder |
| studio | 125 ms | 92 ms | −27 % | 0,999 |
| statue | 133 ms | 101 ms | −24 % | 0,974 |
| montagnes (refaites, une seule passe) | 139 ms | 114 ms | −18 % | 0,990 |
| ville | 107 ms | 97 ms | −9 % | 0,985 |
| temple | 133 ms | 122 ms | −8 % | 0,979 |

La cible de 40 ms est atteinte par le moteur Rust, pas par la page.

## Le rendu entier, plus rapide sans perte visible

28 décembre 2026, PC de référence (i5-7300U, HD 620), six plans de Dark in Nubia, 30 images chacun, l'ancien programme contre le nouveau. Une image = dessin, lecture et envoi à l'encodeur.

| Plan | Avant | Après | Écart |
| --- | --- | --- | --- |
| ouverture (moteur) | 536 ms | 285 ms | −47 % |
| eclat | 357 ms | 166 ms | −53 % |
| kerma | 234 ms | 122 ms | −48 % |
| reisner (photo) | 185 ms | 94 ms | −49 % |
| meroe (moteur) | 561 ms | 321 ms | −43 % |
| ferlini | 957 ms | 450 ms | −53 % |

La préparation d'un plan est plus longue : le programme compare d'abord trois images à une vraie photo.

- **Pixels bruts** (`packages/artistique/src/direct-picture.ts`) : la page est dessinée dans une toile, changée en NV12 par la carte et envoyée telle quelle à FFmpeg. Une page trop différente de sa photo revient toute seule à la photo. `--pictures photo` force l'ancienne façon.
- **Mémoire** : le navigateur gardait 12 Mo par image, soit 2,7 Go après 200. Il fait le ménage toutes les 20 images : 0,6 Go après 400.
- **Formes serrées** (`serrees`, allumé d'office) : un objet dont la boîte est loin n'est pas calculé. Même image au point près ; désert −75 %, pyramides −8 %.
- **Cônes sans blocs voisins** (`voisins: 0, pas: 300`, éteint d'office) : encore plus rapide, et plus juste sur les crêtes. Mais si les distances d'un lieu sont surestimées, le défaut devient des carrés (monument du plan « kandake »). À n'allumer qu'après avoir regardé le plan.
- **Retirés** : la sur-relaxation (de −11 à +10 % selon la scène), le bruit lu dans une texture (1 à 3 s de plus à l'ouverture, reste en essai sous `table`).

Refaire la mesure : `node scripts/bench-rendu.mjs --film <film.json> --cas <cas.json> --scenes a,b --images 45 --passes 3`.

## Se servir du banc

```bash
node --experimental-strip-types scripts/bench-3d.mjs                        # la référence contre « allege »
node --experimental-strip-types scripts/bench-3d.mjs --a reference --b allege --scenes temple,mer
node --experimental-strip-types scripts/bench-3d.mjs --a allege@origin/main --b allege   # avant contre maintenant
node --experimental-strip-types scripts/bench-3d.mjs --a reference --b moteur             # la page contre le moteur Rust
```

Le résultat est dans `tmp/banc-3d/` : `rapport.html` (les images côte à côte), `rapport.json`, `rapport.md`.
Une variante est un fichier de `benchmarks/moteur-3d/variantes/`. Une scène est un fichier de `benchmarks/moteur-3d/scenes/`.

## GitHub Actions

`pipeline.yml` essaie le moteur trois fois : ses tests, le banc `reference` contre `moteur` sur une machine Linux neuve (tâche « Contrôler · moteur 3D »), et une scène 3D dans le film que fabrique le paquet téléchargeable. Ces machines n'ont pas de carte graphique : seule la présence d'une image juste compte, pas les millisecondes.

## Travailler avec les agents

Voir [orchestration.md](orchestration.md).
