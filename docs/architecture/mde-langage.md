# MDE, un langage et non un catalogue

Écrit le 28 décembre 2026, après relecture des demandes de la personne. Première partie : ce qu'elle veut et ce qui a gêné. Seconde partie : le plan. Rien de la seconde partie n'est codé, sauf quand c'est écrit.

## 1. Ce que la personne veut

- Du contenu vidéo de toute durée, même plus d'une heure.
- Une liberté totale.
- Un moteur à elle, rapide, sur un PC modeste.
- Ne pas redessiner ce qui n'a pas changé.
- Un format pensé pour les IA, et pour le motion design.
- Garder une sortie de secours en WebGL.
- Un atelier qui apprend seul, vide au départ.
- Du beau, tout de suite.
- Savoir ce qui se passe.

## 2. Ce qui a gêné

1. **La 3D écrite à la main en WebGL.** 1 270 lignes dans `main` pour une vidéo, puis encore dans NEXORA alors que le moteur existait. Ce travail n'a pas servi aux vidéos suivantes.
2. **Des demandes changées sans le dire.** La règle est maintenant écrite dans [plan-et-verite.md](plan-et-verite.md).
3. **Des murs dans le moteur.** Pas de mot en volume, pas de déformation d'un objet, pas de matière à soi, épaisseur fixe, un `voile` sans ombre ni reflet.
4. **Un format bavard.** 451 pistons animés font 1,2 Mo de positions, faute de formule.
5. **Un flou de mouvement trop cher** : l'image est redessinée jusqu'à dix fois.
6. **Trop de temps à réfléchir et à écrire** : 11 minutes sur 25 pour NEXORA.
7. **Des réponses trop longues, trop techniques**, et trop de phrases sur les limites.

## 3. La vision

> Tu décris. MDE fabrique. Et ce que MDE ne connaît pas, tu l'inventes dedans.

- `mde.json` dit **ce qu'on voit**. Le moteur décide **comment** le calculer, avec quelle mémoire et dans quel ordre.
- Un élément prêt à l'emploi est un raccourci, jamais un mur : il est écrit dans le même langage que ce que la personne écrit.
- MDE connaît toute la vidéo d'avance. C'est sa force sur un moteur de jeu : il sait ce qui reste fixe, ce qui sert plus tard et ce qui ne sert plus.

### Quatre niveaux, mélangés dans une même scène

| Niveau | On écrit | Exemple |
| --- | --- | --- |
| 1 | Un nom | `"matiere": "laque"` |
| 2 | Une formule | `"tourne": [0, "sin(t * 3.) * 40.", 0]` |
| 3 | Une fonction WGSL | `"deforme": "./vague.wgsl"` |
| 4 | Son propre dessin | `./mot.tsx`, avec React, GSAP ou WebGL 2 |

### Ce qui est repris de Rattle

[Rattle](https://github.com/anthropics/rattle) est le langage de recherche d'Anthropic, publié le 17 décembre 2026. On n'écrit pas le moteur avec : il ne produit que des programmes Linux et n'est pas maintenu. On reprend quatre idées.

| Rattle | MDE |
| --- | --- |
| Une fonction promet son résultat | Une scène promet ce qu'on doit voir : `garantit` |
| Une erreur dit ce qui manque et quoi coller | Une erreur donne la mesure, la cause et un essai de correction |
| Seul ce qui a changé est revérifié | Contrôler un objet ou un instant, pas toute la vidéo |
| On n'affaiblit pas une promesse pour réussir | L'IA corrige l'image, jamais la règle ; un changement de règle est montré à la personne |

Ce sont des contrôles sur l'image, pas des preuves mathématiques. Aucun ne dit si c'est beau.

## 4. Le format visé

Tout s'ajoute au format actuel. Un projet d'aujourd'hui doit donner la même image demain.

```json
{ "sol": "studio",
  "avec": { "volume": "S(0.4, 0.9, t)", "brille": "S(0.9, 1.3, t)" },
  "objets": [
    { "nom": "titre", "forme": { "mot": "brille", "epaisseur": "0.4 * volume" },
      "matiere": { "nom": "chrome", "rugosite": "1. - brille" },
      "deforme": "./vague.wgsl" },
    { "forme": "cylindre", "nombre": 451,
      "position": ["cos(i * 2.4) * sqrt(i) * .35", "sin(t * 3. - i * .02) * .8", "sin(i * 2.4) * sqrt(i) * .35"] }
  ],
  "garantit": { "titre.dans_image": true, "titre.silhouette": "> 0.7", "temps_par_image": "< 40 ms" } }
```

Dans une formule : `t` la seconde, `i` le numéro, `n` combien ils sont, `temps` le battement, `son` le volume de la musique, les noms de `avec`, et les fonctions du langage WGSL.

## 5. Le plan

Une étape est finie quand sa preuve existe. Chaque étape se juge sur le même showreel de 10 secondes et sur l'entraînement 5.

| # | Étape | Où | Preuve |
| --- | --- | --- | --- |
| 1 | **Flou rapide.** Ne compter que ce qui est visible, puis un ou deux passages étalés selon la vitesse | `rendu/vue.rs`, `rendu/passes.rs` | Showreel sous 35 s, images comparées aux dix passages |
| 2 | **Formules.** Un lecteur unique, calculé par le processeur pour placer, traduit en WGSL pour les formes | nouveau `formule.rs`, `scene.rs` | TIMING passe de 1,2 Mo à moins de 2 Ko, même image |
| 3 | **`nombre` et objets groupés.** Même forme et même matière : un seul ordre de dessin | `rendu/ouverture.rs` | 451 pistons : 1 ordre au lieu de 451 |
| 4 | **Toute forme devient une vraie maille.** Une formule ou un code WGSL remplit la même liste de points qu'un `.glb` : ombre, reflet et matières suivent | `maille.rs`, `nuee.rs`, une étape de calcul | Le losange qui devient un cube, avec son ombre |
| 5 | **`mot`.** Une vraie police, une épaisseur qui change, une lettre par objet, des faces assez découpées pour se déformer | nouveau `lettres.rs` | Un mot de 2 s : plat, volume, brillant, déformé, sans fichier à côté |
| 6 | **`deforme` et matière à soi.** Deux fonctions WGSL, vérifiées avant le rendu, avec la ligne fautive | `shaders/scene.wgsl`, `matiere.rs` | Trois styles sans toucher au moteur : créature, peinture, matière inventée |
| 7 | **`garantit`.** Mesures sur l'image : cadre, silhouette, contact avec le sol, temps. Erreur avec cause et essai | nouveau `controle.rs`, réponses du MCP | Dix défauts mis exprès, combien sont trouvés et corrigés sans regarder d'image |
| 8 | **Ne pas redessiner.** Décor, ombres et reflets gardés tant que rien ne bouge ; formule sans `t` calculée une fois | `rendu/` | Temps d'une scène à caméra fixe, avant et après |
| 9 | **Longue durée.** Chapitres, reprise après un arrêt, mémoire limitée à la scène en cours et à la suivante | `packages/artistique`, `queue.rs` | Dix minutes, puis une heure : temps et mémoire relevés |
| 10 | **Mémoire d'un instant à l'autre** (eau, fumée, chocs). Des étapes enregistrées pour reprendre au milieu | après 4 et 9 | La même image, en lisant depuis le début ou depuis le milieu |

**Ordre :** 1, 2, 3 d'abord, parce qu'elles servent à toutes les vidéos. Puis 5 et 6 pour créer. L'étape 4 porte 5 et 6 : elle passe juste avant.

### Ce qui reste ouvert

- **Le danger d'un code inconnu.** Un code WGSL ne lit aucun fichier, mais il peut bloquer la carte graphique : il faut une durée maximale par image. Un composant `.tsx` tourne dans une page de Chrome : ses accès sont à vérifier.
- **Passer d'une forme à une autre** quand elles n'ont pas le même nombre de points, comme un mot vers un modèle.
- **La 2D et la 3D sous les mêmes formules** : les calques React reçoivent déjà `t` et `temps`, pas encore `avec`.

## 6. L'entraînement 5

Une vidéo d'une minute, faite par le MCP, qui se sert de tout ce que MDE sait faire aujourd'hui. Elle montre où sont les murs avant de coder. Ce qu'elle a appris est noté à la fin de ce fichier et dans `entrainement/HISTORIQUE.md`.

### Ce qu'il a appris

« Le point sur les i », fait le 28 décembre 2026. Une boule orange est le point du i de neuf mots, et chaque mot montre une technique.

| Mur rencontré | Étape qui l'enlève |
| --- | --- |
| Onze lettres `.glb` fabriquées à côté | 5, `mot` |
| Le mot déformé a dû être dessiné en WebGL, 120 lignes | 6, `deforme` |
| Changer de matière demande deux copies de chaque lettre | 2, formules dans `matiere` |
| 44 Ko de positions pour une boule qui saute sur sept lettres | 2, formules |
| Le tube de « ligne » n'a pas d'ombre | 4, une vraie maille |
| Un mot sorti du cadre en montagne, vu seulement sur l'aperçu | 7, `garantit` |

Un plan muet de moins de 1,5 seconde était refusé. Depuis le 28 décembre 2026, c'est un simple avertissement, à la demande de la personne. Le rendu ne rallonge plus ces plans en silence : trois plans 3D de 0,5 s font 45 images.
