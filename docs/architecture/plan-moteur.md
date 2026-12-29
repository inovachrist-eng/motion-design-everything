# Plan du moteur, après le showreel fait deux fois

Le 28 décembre 2026, le même film de 10 secondes a été fait avec le moteur Rust, puis avec Three.js 0.188 et WebGL 2. Mêmes lettres, mêmes mouvements, même caméra, même musique, même règle de flou de mouvement. Petit PC : HD 620, 8 Go. Tout est dans `benchmark/analysis/showreel/`.

## Ce qui a été mesuré

Le film entier, démarrage et encodage compris, trois passages :

| | Moteur Rust | Three.js |
|---|---:|---:|
| Film de 10 s, 1080p, 300 images | 87, 92 et 93 s | 64, 65 et 69 s |
| Mémoire au plus haut | 902 Mo, plus 351 Mo pour FFmpeg (une mesure) | 980 Mo, tout Chrome compris |

**Three.js est plus rapide d'environ 27 %.** Par plan, en millisecondes par image :

| Plan | Moteur, avec flou | Three.js, avec flou | Moteur, sans flou | Three.js, sans flou |
|---|---:|---:|---:|---:|
| 1. WEIGHT, six lettres | 194 à 198 | 159 à 193 | 42 | 23 |
| 2. TIMING, 458 objets | 486 à 519 | 280 à 318 | 79 | 37 |
| 3. FLOW, 240 000 grains | 217 à 241 | 209 à 240 | 38 | 68 |
| 4. DEPTH, tube et sol poli | 217 à 232 | 155 à 180 | 40 | 36 |
| 5. CLAUDE, vingt et un objets | 134 à 171 | 99 à 111 | 34 | 21 |

Les colonnes « avec flou » contiennent l'encodage, les colonnes « sans flou » non. Sans flou, les 24 premières images de chaque plan ; un seul passage. Three.js « sans flou » ne contient pas le retour de l'image vers le processeur, le moteur si.

## D'où vient le temps

1. **Le flou de mouvement.** L'image entière est redessinée 4 à 8 fois en moyenne, 10 au plus. C'est environ les quatre cinquièmes du temps.
2. **Un objet caché compte encore.** Dans FLOW, la balle disparaît à 0,06 s mais fait toujours monter le nombre de passages. Sans elle, le même plan passe de 258 à 44 ms par image.
3. **Un ordre de dessin par objet.** 451 pistons identiques font 451 ordres, parce que chacun a ses `cles`. Un passage de ce plan coûte 36 ms à la carte, contre 15 à 20 pour les autres.
4. **Environ 6 ms par passage hors des étapes chronométrées.** La cause n'est pas prouvée : attente du pilote ou envoi séparé de chaque passage.

## Ce que montrent les images

- **Mieux dans le moteur :** reflets du tube laqué, orange plus franc, fond qui a de la profondeur, éclat des grains.
- **Mieux dans Three.js :** noirs plus profonds sur les lettres, ombre et reflet du tube, aucun halo rose autour de la balle sur le bleu.
- **Manque au moteur :** des lettres en volume. Il a fallu les fabriquer à côté.

## Le plan

Chaque étape est mesurée avant et après avec ce même film. Une étape qui ne gagne rien, ou qui abîme l'image, est retirée. Les gains sont des estimations, sauf la première, déjà essayée.

| # | Étape | Où | Gain attendu | Vérifier |
|---|---|---|---|---|
| 1 | Ne compter pour le flou que ce qui est visible à cet instant | `rendu/vue.rs` | FLOW : environ 5 fois plus rapide | mêmes images, au grain près |
| 2 | Flou par vitesse : un ou deux passages, puis chaque pixel étalé le long de son mouvement | `rendu/passes.rs`, nouvelle étape, un tampon de vitesses | film vers 25 à 35 s | comparer aux 10 passages : rotation, objets qui se croisent, bords |
| 3 | Regrouper les objets de même forme et même matière en un seul ordre | `rendu/ouverture.rs` | TIMING : passage de 36 à 20 ms environ | mêmes images |
| 4 | Un seul envoi à la carte par image, au lieu d'un par passage | `rendu/passes.rs` | jusqu'à 6 ms par passage restant ; à prouver | chronomètre `MDE_3D_CHRONO` |
| 5 | Une forme `mot` : texte, police, épaisseur, une lettre par objet | nouveau `lettres.rs` | plus aucun fichier à fabriquer | un mot écrit dans `film.json` |
| 6 | Le tube et les voiles pleins ont une ombre et un reflet | `shaders/nuee.wgsl`, étapes ombres et reflet | qualité | plan DEPTH |
| 7 | Noirs plus profonds, halo sans couleur fausse | `shaders/fin.wgsl`, `scene.wgsl` | qualité | WEIGHT et TIMING |
| 8 | Un mouvement écrit en formule (`onde`, `ressort`) au lieu de centaines de clés | `scene.rs` | un plan de 1,2 Mo en quelques lignes, moins de tokens | TIMING réécrit |

**Le but :** le même film en moins de 35 secondes, donc deux fois plus vite que Three.js, sans perdre en beauté. Si l'étape 2 ne tient pas sa qualité, on garde plusieurs passages, moins nombreux, avec un petit étalement entre eux.

Ordre conseillé : 1 et 2 d'abord, elles portent presque tout le gain. Puis 5, qui manque le plus pour créer.

## Fait le 28 décembre 2026

| Plan | Avant | Après |
|---|---|---|
| WEIGHT | 190 ms | 157 ms |
| TIMING | 513 ms | 325 ms |
| FLOW | 183 ms | 85 ms |
| DEPTH | 194 ms | 178 ms |
| CLAUDE | 124 ms | 109 ms |

Un seul tour, sans encodage ; le bruit va de 5 à 15 %.

- **Étapes 1, 3 et 4 faites.** Pour l'étape 3, le gain vient du dessin du plus proche au plus loin, pas du nombre d'ordres.
- **Réserve :** FLOW à 1,80 s est environ 3 % plus clair (ressemblance 0,980), même aspect à l'œil.
- **Essayé et retiré :** couper le MSAA 4× quand le flou a au moins 4 passages. Beaucoup plus rapide, mais les bords deviennent des escaliers.
- **Pas essayé :** le flou par vitesse (étape 2), et ne redessiner que la zone qui bouge.

## Refaire la mesure

```powershell
node benchmark/analysis/showreel/mesure.mjs
```

Trois à quatre minutes, rien d'autre d'ouvert. Les plans et les vidéos ne sont pas dans Git : `node benchmark/analysis/showreel/scenario.mjs` et `son.mjs` les refont d'abord. `film-moteur.mjs` et `film-three.mjs` refont un seul côté. `MDE_3D_CHRONO=1` affiche le temps de chaque étape, le nombre d'instants mêlés et le temps du processeur. `THREE` donne le dossier de Three.js s'il a changé de place.
