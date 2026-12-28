# Moteur 3D et 2,5D rapide

Branche de travail : `moteur/3d-rapide`. État : plan écrit le 27 décembre 2026.
Les lots 0 et 1 sont faits dans cette branche. **Les lots 2 à 7 attendent le feu vert de la personne** : aucun agent n'est lancé et aucune ligne du moteur Rust n'est écrite avant.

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

Le film choisit la voie seul, scène par scène. La personne et l'IA décrivent ce qu'elles veulent voir, jamais la technique.

La scène commune est un fichier JSON lisible. Un modèle fait ailleurs y entre au format glTF, qu'il vienne de Blender, de Sketchfab ou d'un disque.

## Les lots

Un lot est fini quand le banc d'essai le prouve : plus rapide **et** aussi beau (voir « La règle de qualité »).

| Lot | Contenu | Gain attendu sur le dessin | État |
| --- | --- | --- | --- |
| 0 | Banc d'essai, comparaison A contre B, GitHub Actions de la branche | permet de savoir | fait |
| 1 | Portail en direct, réglages de puissance, composants 3D prêts à l'emploi | moins d'essais ratés | fait |
| 2 | Calcul point par point allégé : passe rapide en petit, objets hors champ sautés, bruit et relief préparés une fois | 40 à 60 % | attend |
| 3 | Triangles et ombres dans la page actuelle (WebGL2) | 75 à 85 % | attend |
| 4 | Décors presque fixes changés en plans 2,5D, tout seuls | 80 à 90 % sur ces scènes | attend |
| 5 | Images données directement à l'encodeur, sans JPEG | 20 à 40 ms de moins par image | attend |
| 6 | Moteur Rust (`crates/ms-scene`), avec `wgpu` | à mesurer contre le lot 3 | attend |
| 7 | Import glTF, choix automatique de la voie, passerelles Blender facultatives | | attend |

Les pourcentages sont des estimations. Seul le banc d'essai fait foi.

### Le moteur Rust (lot 6)

Le même programme doit marcher partout. `wgpu` parle à Direct3D 12, Vulkan, Metal et OpenGL avec le même code, et se passe de carte graphique au besoin.

Au premier lancement, il mesure la machine et choisit un niveau :

| Niveau | Machine | Ce qui change |
| --- | --- | --- |
| Léger | sans carte graphique, ou 4 Go | ombres simples, moins de triangles, textures réduites |
| Normal | puce intégrée comme la HD 620 | ombres douces, brume, reflets simples |
| Large | carte dédiée | tout, et plusieurs scènes à la fois |

Le film garde la même composition aux trois niveaux.

Optimisations prévues, dans l'ordre où elles rapportent :

1. ne dessiner que ce que la caméra voit (volumes englobants) ;
2. dessiner en une fois les objets répétés (colonnes, foule, herbe) ;
3. moins de triangles au loin ;
4. ombres gardées tant que ni la lumière ni l'objet ne bougent ;
5. réutiliser l'image précédente quand la caméra glisse à peine ;
6. calculs d'une image répartis sur tous les cœurs.

Le lot 6 commence par un essai d'une scène. Il continue seulement si l'essai bat le lot 3 d'au moins 20 %, ou s'il fonctionne là où la page web échoue.

## La règle de qualité

Le banc dessine la même scène avec A (la référence) et B (le candidat), au même instant, puis compare les deux images.

| Verdict | Condition |
| --- | --- |
| Gagné | B est plus rapide de 5 % au moins, et la ressemblance (SSIM) est de 0,97 au moins sur chaque scène |
| À regarder | B est plus rapide, mais une scène change d'aspect : une personne ou l'orchestrateur compare les images |
| Refusé | B est plus lent, ou une image est vide |

Une technique différente ne donne jamais les mêmes points. « À regarder » n'est donc pas un échec : c'est la planche A | B qui décide.

## Premiers gains mesurés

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

La cible de 40 ms n'est pas atteinte : c'est le travail des lots 2 à 6.

## Se servir du banc

```bash
node --experimental-strip-types scripts/bench-3d.mjs                        # la référence contre « allege »
node --experimental-strip-types scripts/bench-3d.mjs --a reference --b allege --scenes temple,mer
node --experimental-strip-types scripts/bench-3d.mjs --a allege@origin/main --b allege   # avant contre maintenant
```

Le résultat est dans `tmp/banc-3d/` : `rapport.html` (les images côte à côte), `rapport.json`, `rapport.md`.
Une variante est un fichier de `benchmarks/moteur-3d/variantes/`. Une scène est un fichier de `benchmarks/moteur-3d/scenes/`.

## GitHub Actions

`.github/workflows/moteur-3d.yml` ne part que sur cette branche, ou à la main avec le choix de A et de B. Il dessine sans carte graphique : seuls les **rapports** entre A et B comptent, pas les millisecondes.

Quand la branche sera fusionnée, la tâche `comparer` rejoindra `pipeline.yml` après « Contrôler · moteurs vidéo », et ce fichier sera supprimé.

## Travailler avec les agents

Voir [orchestration.md](orchestration.md).
