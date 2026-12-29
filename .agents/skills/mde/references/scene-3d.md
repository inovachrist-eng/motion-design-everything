# A scene in real 3D, written in `film.json`

`scene-3d` is drawn by the 3D engine of Motion Studio: shadows, reflections, haze, crowd, in about 40 ms per picture on a small PC. No code. Titles and drawings are laid on top, in the next layers.

```json
{ "id": "salle", "durationSec": 6, "narrationMode": "silent",
  "layers": [
    { "use": "scene-3d", "props": { "lieu": "temple", "moment": "soir", "camera": "avance" } },
    { "use": "./titre.tsx", "props": { "texte": "The hall of a hundred columns" } }
  ] }
```

It works in a film made of layers (`mde/v5`, the one of [film.md](film.md)), not in the voiced film `mde/v9`. It goes alone in the first layer, without `place`, `de` or `a`. An error is refused before the render, with the possible names.

## Start from a place, then make it yours

`lieu`: `desert`, `temple`, `pyramides`, `statue`, `ville`, `montagnes`, `mer`, `studio`, `village`, `foret`.

A place as it comes is everyone's setting. Change at least the time of day, the camera and one thing placed in it, the one the sentence talks about. Without `lieu`, the scene starts empty: `sol` and `objets` fill it, and the camera places itself to see everything.

| Setting | Values |
| --- | --- |
| `moment` | `aube` (dawn), `jour` (day), `soir` (evening), `nuit` (night) |
| `sol` | `studio`, `poli`, `sable`, `dunes`, `collines`, `montagnes`, `herbe`, `neige`, `dalles`, `rue`, `terre`, `aucun` |
| `eau` | height of the water in metres |
| `camera` | `avance`, `recule`, `tourne`, `monte`, `longe`, `orbite`, `fixe`; `force` from 0 to 3 |
| `cadre` | `large`, `moyen`, `proche` |
| `vue` | `{ "position": [x, y, z], "regard": [x, y, z], "focale": 1.6 }` |
| `trajet` | waypoints: `[{ "a": 0, "position": […], "regard": […] }, { "a": 4, … }]` |
| `soleil` | `{ "cote": -40, "hauteur": 15, "couleur": "#ffb070", "force": 1 }` |
| `ciel` | `{ "haut": "#…", "horizon": "#…", "ambiance": 0.6 }` |
| `lumieres` | up to 4 lamps: `{ "position", "couleur", "force", "vacille" }`; the first one casts shadows |
| `brume`, `nuages`, `eclat` | haze, 1 is that of the place; clouds from 0 to 1; halo of the lights |
| `grain`, `vignette` | the grain and the shadow of the edges, already there: 1 by default, 0 removes them. No `finition` layer on top: it would have the page photographed at every picture |
| `atmosphere` | `neige`, `poussiere`, `braises`, `pluie` |
| `nettete` | `{ "sur": [x, y, z], "flou": 1 }`: blurred in front and behind |
| `personnes` | how many people, in a place that has some |
| `couleur`, `image` | for the `studio` |
| `fond`, `nuees`, `flou_mouvement`, `reflets` | a plain background, points and lines of light, the blur of what moves, studio lighting: [scene-hdr.md](scene-hdr.md) |

Metres: x to the right, y up, z towards the person watching. A person is 1.75 tall.

## The objects

```json
"objets": [
  { "forme": "statue", "taille": 6, "position": [0, 0, -4], "matiere": "granit" },
  { "forme": ["personne", "femme"], "taille": 1.75, "marche": [0.8, 0], "repete": { "nombre": 12, "zone": [9, 5], "taille": [0.92, 1.08] } },
  { "fichier": "$assets.vase", "taille": 0.6, "position": [2, 0, 1] },
  { "forme": "photo", "image": "$assets.rue", "taille": [3, 2, 0.05], "position": [-3, 1.5, 0], "tourne": 20 }
]
```

- **Shapes**: `boite`, `sphere`, `cylindre`, `cone`, `tore`, `socle`, `photo`, `ecran`, `pyramide`, `pyramide-lisse`, `obelisque`, `colonne`, `portique`, `mur`, `escalier`, `statue`, `personne`, `femme`, `palmier`, `arbre`, `sapin`, `herbe`, `rocher`, `falaise`, `bateau`, `maison`, `maison-terre`, `batiment`, `tour`, `lampadaire`, `vase`, `feu`.
- **An object up close**, in metal or glass: `profil`, `nom` and `suit`, in [scene-hdr.md](scene-hdr.md).
- **A model made elsewhere**: `fichier`, a `.glb` declared in `imports.assets` with the type `modele`. Check its licence.
- **`taille`**: a number is the height; `[width, height, depth]` stretches. `position` is the middle of the bottom of the object, even for a sphere or a `.glb`: to place its centre, subtract half the height.
- **`matiere`**: `platre`, `mat`, `plastique`, `noir`, `sable`, `neige`, `gres`, `calcaire`, `granit`, `marbre`, `or`, `cuivre`, `metal`, `roche`, `pierre-grise`, `terre`, `eau`, `facade`, `montagne`, `image`, `ecran`, `lin`, `nuit`, `turquoise`, `rouge`, `bois`, `ecorce`, `feuille`, `herbe`, `prairie`, `rue`, `poli`, `flamme`, `lampe`, `tuile`, `dalles`, `peau`. Your own: `{ "nom": "mat", "couleur": "#c33", "brillance": 0.4, "reflet": 0.2, "relief": 0.1, "lueur": 0 }`. `couleur` alone tints the object.
- **Several**: `repete` with `nombre` (or `[x, y, z]`), `pas` in rows, `zone` at random, `rond` in a circle, `couloir` to keep a passage, `graine` for another randomness.
- **Move**: `cles` (`[{ "a": 1, "position": […], "tourne": 90, "taille": 1.2 }, …]`), `toupie`, `flotte`, `marche` (metres per second), `apparait`, and `de`, `a` to show only for a while. `"$voice.mot"` aligns a moment on the voice.

## Making it beautiful

- **A subject, a foreground, a background.** An object close to the camera, cut by the edge, gives depth more surely than ten objects far away.
- **The sun low** (`hauteur` from 8 to 25) and from the side. It draws the shapes; from above, it flattens them.
- **A human silhouette** gives the scale. Without it, a pyramid is any size you like.
- **A single movement per shot**, slow enough to read. The next shot changes scale or direction.
- Faces are simple: people from afar, from behind, or backlit. Up close, a real photo or a real video.
- A whole film in 3D is tiring. It serves where filming is impossible: a vanished place, the inside of a thing, an impossible journey.
- Text in volume: no. The title goes in a layer, it stays sharp.

The rest, light and focal lengths: [volume.md](volume.md). Movements: [camera.md](camera.md).
