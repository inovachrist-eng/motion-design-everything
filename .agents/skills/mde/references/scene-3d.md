# Une scène en vraie 3D, écrite dans `film.json`

`scene-3d` est dessinée par le moteur 3D de Motion Studio : ombres, reflets, brume, foule, en 40 ms par image environ sur un petit PC. Aucun code. Les titres et les dessins se posent par-dessus, dans les calques suivants.

```json
{ "id": "salle", "durationSec": 6, "narrationMode": "silent",
  "layers": [
    { "use": "scene-3d", "props": { "lieu": "temple", "moment": "soir", "camera": "avance" } },
    { "use": "./titre.tsx", "props": { "texte": "La salle aux cent colonnes" } }
  ] }
```

Elle marche dans un film à calques (`mde/v5`, celui de [film.md](film.md)), pas dans le film à voix `mde/v9`. Elle va seule dans le premier calque, sans `place` ni `de` ni `a`. Une erreur est refusée avant le rendu, avec les noms possibles.

## Partir d'un lieu, puis le rendre à toi

`lieu` : `desert`, `temple`, `pyramides`, `statue`, `ville`, `montagnes`, `mer`, `studio`, `village`, `foret`.

Un lieu tel quel, c'est le décor de tout le monde. Change au moins l'heure, la caméra et une chose posée dedans, celle dont parle la phrase. Sans `lieu`, la scène commence vide : `sol` et `objets` la remplissent, et la caméra se place seule pour tout voir.

| Réglage | Valeurs |
| --- | --- |
| `moment` | `aube`, `jour`, `soir`, `nuit` |
| `sol` | `studio`, `poli`, `sable`, `dunes`, `collines`, `montagnes`, `herbe`, `neige`, `dalles`, `rue`, `terre`, `aucun` |
| `eau` | hauteur de l'eau en mètres |
| `camera` | `avance`, `recule`, `tourne`, `monte`, `longe`, `orbite`, `fixe` ; `force` de 0 à 3 |
| `cadre` | `large`, `moyen`, `proche` |
| `vue` | `{ "position": [x, y, z], "regard": [x, y, z], "focale": 1.6 }` |
| `trajet` | points de passage : `[{ "a": 0, "position": […], "regard": […] }, { "a": 4, … }]` |
| `soleil` | `{ "cote": -40, "hauteur": 15, "couleur": "#ffb070", "force": 1 }` |
| `ciel` | `{ "haut": "#…", "horizon": "#…", "ambiance": 0.6 }` |
| `lumieres` | jusqu'à 4 lampes : `{ "position", "couleur", "force", "vacille" }` ; la première fait des ombres |
| `brume`, `nuages`, `eclat` | 1 est la brume du lieu ; nuages de 0 à 1 ; halo des lumières |
| `grain`, `vignette` | le grain et l'ombre des bords, déjà là : 1 d'office, 0 les enlève. Pas de calque `finition` par-dessus : il ferait photographier la page à chaque image |
| `atmosphere` | `neige`, `poussiere`, `braises`, `pluie` |
| `nettete` | `{ "sur": [x, y, z], "flou": 1 }` : flou devant et derrière |
| `personnes` | combien, dans un lieu qui en a |
| `couleur`, `image` | pour le `studio` |
| `fond`, `nuees`, `flou_mouvement`, `reflets` | un fond uni, des points et des traits de lumière, le flou de ce qui bouge, l'éclairage de studio : [scene-hdr.md](scene-hdr.md) |

Les mètres : x à droite, y en haut, z vers la personne qui regarde. Une personne mesure 1,75.

## Les objets

```json
"objets": [
  { "forme": "statue", "taille": 6, "position": [0, 0, -4], "matiere": "granit" },
  { "forme": ["personne", "femme"], "taille": 1.75, "marche": [0.8, 0], "repete": { "nombre": 12, "zone": [9, 5], "taille": [0.92, 1.08] } },
  { "fichier": "$assets.vase", "taille": 0.6, "position": [2, 0, 1] },
  { "forme": "photo", "image": "$assets.rue", "taille": [3, 2, 0.05], "position": [-3, 1.5, 0], "tourne": 20 }
]
```

- **Formes** : `boite`, `sphere`, `cylindre`, `cone`, `tore`, `socle`, `photo`, `ecran`, `pyramide`, `pyramide-lisse`, `obelisque`, `colonne`, `portique`, `mur`, `escalier`, `statue`, `personne`, `femme`, `palmier`, `arbre`, `sapin`, `herbe`, `rocher`, `falaise`, `bateau`, `maison`, `maison-terre`, `batiment`, `tour`, `lampadaire`, `vase`, `feu`.
- **Un objet de près**, en métal ou en verre : `profil`, `nom` et `suit`, dans [scene-hdr.md](scene-hdr.md).
- **Un modèle fait ailleurs** : `fichier`, un `.glb` déclaré dans `imports.assets` avec le type `modele`. Vérifie sa licence.
- **`taille`** : un nombre est la hauteur ; `[largeur, hauteur, profondeur]` étire. `position` est le milieu du bas de l'objet, même pour une sphère ou un `.glb` : pour placer son centre, retire la moitié de la hauteur.
- **`matiere`** : `platre`, `mat`, `plastique`, `noir`, `sable`, `neige`, `gres`, `calcaire`, `granit`, `marbre`, `or`, `cuivre`, `metal`, `roche`, `pierre-grise`, `terre`, `eau`, `facade`, `montagne`, `image`, `ecran`, `lin`, `nuit`, `turquoise`, `rouge`, `bois`, `ecorce`, `feuille`, `herbe`, `prairie`, `rue`, `poli`, `flamme`, `lampe`, `tuile`, `dalles`, `peau`. À toi : `{ "nom": "mat", "couleur": "#c33", "brillance": 0.4, "reflet": 0.2, "relief": 0.1, "lueur": 0 }`. `couleur` seule teinte l'objet.
- **Plusieurs** : `repete` avec `nombre` (ou `[x, y, z]`), `pas` en rang, `zone` au hasard, `rond` en cercle, `couloir` pour garder un passage, `graine` pour un autre hasard.
- **Bouger** : `cles` (`[{ "a": 1, "position": […], "tourne": 90, "taille": 1.2 }, …]`), `toupie`, `flotte`, `marche` (mètres par seconde), `apparait`, et `de`, `a` pour ne montrer qu'un temps. `"$voice.mot"` cale un instant sur la voix.

## Que ce soit beau

- **Un sujet, un premier plan, un fond.** Un objet près de la caméra, coupé par le bord, donne la profondeur plus sûrement que dix objets au loin.
- **Le soleil bas** (`hauteur` de 8 à 25) et de côté. Il dessine les formes ; au-dessus, il les écrase.
- **Une silhouette humaine** donne l'échelle. Sans elle, une pyramide mesure ce qu'on veut.
- **Un seul mouvement par plan**, et assez lent pour lire. Le plan suivant change d'échelle ou de sens.
- Les visages sont simples : personnes de loin, de dos, ou en contre-jour. De près, une vraie photo ou une vraie vidéo.
- Un film entier en 3D fatigue. Elle sert où l'on ne peut pas filmer : un lieu disparu, l'intérieur d'une chose, un trajet impossible.
- Du texte en volume : non. Le titre va dans un calque, il reste net.

Le reste, lumière et focales : [volume.md](volume.md). Mouvements : [camera.md](camera.md).
