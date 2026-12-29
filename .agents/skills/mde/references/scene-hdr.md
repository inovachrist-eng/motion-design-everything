# Light, points and lines, without writing a shader

`scene-hdr` is the 3D engine of Motion Studio starting from black: halo, motion blur and lens blur are already there. **Do not write your own WebGL engine**: it is expensive and slower. When a shape is missing, write that shape alone, with `code`.

```json
{ "id": "naissance", "durationSec": 6, "narrationMode": "silent", "layers": [
  { "use": "scene-hdr", "props": {
    "fond": ["#06222c", "#010406"],
    "trajet": [{ "a": 0, "position": [0, 0.4, 5], "regard": [0, 0, 0] }, { "a": 6, "position": [1.5, 0, 3.2], "regard": [0, 0, 0] }],
    "nettete": { "sur": [0, 0, 0], "flou": 0.5 },
    "nuees": [
      { "genre": "points", "forme": ["nuage", "meduse"], "nombre": 120000, "couleur": ["#7fe9e0", "#2fa6c8"], "eclat": 1.4, "souffle": 0.01,
        "cles": [{ "a": 1, "forme": "nuage" }, { "a": 3.5, "forme": "meduse" }, { "a": 5, "desordre": 0, "eclat": 1.4 }, { "a": 6, "desordre": 2.5, "eclat": 0, "elan": "lance" }] },
      { "genre": "traits", "forme": "flux", "nombre": 120, "couleur": ["#0aa6d8", "#d8fbff"], "eclat": 0.6, "grandeur": 2, "coule": 0.3, "trace": 0, "cles": [{ "a": 2, "trace": 1 }] }
    ] } },
  { "use": "./titre.tsx", "de": 4 } ] }
```

Alone in the first layer. The words are laid in the next layers. All the settings of [scene-3d.md](scene-3d.md) work too: `vue`, `trajet`, `camera`, `lumieres`, `objets` (boxes, metal, `.glb` models), `brume`, `eclat` (the halo). The starting place is called `vide`.

## A swarm (`nuees`)

| Setting | Values |
| --- | --- |
| `genre` | `points`, `traits` (each one a line), `voile` (a surface), `plaque` (a stack of engraved glass plates) |
| `forme` | `sphere`, `anneau`, `helice`, `plan`, `vague`, `galaxie`, `tunnel`, `nuage`, `cube`, `meduse`, `flux`, `circuit`, `ruban`, `image`, `code`. A list, to go from one to another with `cles` |
| `image` | `$assets.logo`: the points settle on its light parts (light on black or transparent). A word, a brand, a silhouette |
| `nombre`, `fil` | points (20,000, one million at most), lines (400) and segments per line (64), rows of the veil (97) |
| `taille` | in metres: 0.004 to 0.02 |
| `couleur` | one, or two: from the start to the end of the line |
| `eclat` | 1 reads well whatever the number; above 1.5 the halo rises |
| `opaque` | 0: light. 1: matter, for a veil lit by `lumieres` or ink on a light `fond` |
| `brillance` | for an opaque veil: 0 matt, 1 metal, which reflects each lamp like a large light box |
| `position`, `tourne`, `toupie`, `grandeur` | a shape fits in a radius of about 1 metre |
| `desordre`, `souffle` | scattering in metres; living drift |
| `trace` | part already drawn, from 0 to 1: the head of the line is bright |
| `coule` | pulses that run along the lines, per second |
| `egal` | for lines: 1, all of the same thickness and brightness. A technical drawing; without it, a living tangle |
| `de`, `a` | seconds between which it is there |

`cles`: `[{ "a": 2, "eclat": 0 }, …]` with `forme`, `eclat`, `taille`, `desordre`, `souffle`, `trace`, `grandeur`, `position`, `tourne`, and `elan` (`doux`, `droit`, `rebond`, `lance`). A setting starts from its initial value and reaches each key where it is written. Write a key to hold it before changing it.

`flou_mouvement` is 0.5, as in cinema. What does not move costs nothing more.

## A shape of your own

`"code": "./creature.wgsl"`, a file of the project, or the text directly. A single function gives the place of each point, line or surface:

```wgsl
fn forme(k: f32, s: f32, t: f32) -> vec3f { // k: which one, from 0 to 1; s: where on it, from 0 to 1; t: second of the scene
  let a = s * TOUR; let r = 1. + .2 * sin(a * 5. + t);
  return vec3f(cos(a) * r, (k - .5) * .4, sin(a) * r);
}
```

Ready to use inside: `TOUR`, `S(a, b, x)` (smooth passage), `n3(p)` (noise), `hasard3(u32(k * 65536.), 1u)`. The same function serves the three kinds: points on an almost transparent `voile` give a body. A mistake is reported before the render, with its line.

## A technical plan, a wireframe

- **Plates**: `{ "genre": "plaque", "nombre": 7, "motif": ["grille", "cercles", "rayons", "points"], "trou": [0.64, 0, 0.64, 0], "coin": 0.34, "ecart": 0.42, "opaque": 0.8, "couleur": ["#93b4cc", "#19c8ee"] }`. Patterns: `grille`, `cercles`, `rayons`, `points`, `uni`; `motif` and `trou` repeat from one plate to the next, four at most. They stack on the z axis, half-side of one metre. In `cles`: `ecart` opens them, `trace` makes them grow from the centre, `balai` (from -2.4 to 3.6) sweeps a band of light over them.
- **Lines that join**: a shape in pieces with `code` and `"egal": 1`. Each piece can come from elsewhere, then take its place.
- **The light of each line, or of each point**: beside `forme`, a second function, `fn eclaire(k: f32, s: f32, t: f32) -> vec2f`. The first number goes from the first to the second colour, the second multiplies the brightness. This is how a wave of light runs through an architecture. A brightness of 0 hides the point: a cloud in disorder can go out in a lens and come out again as a grid.
- A long focal length (`focale` of 2.3, camera at 9 or 12 metres) renders a technical drawing; 1.6 up close distorts it. Lines of 0.0035, background almost black, a very pale grid behind.

## A real object: metal, glass, studio light

The place `vide` lights like a photo studio: large light boxes reflect in the materials. `reflets` sets their strength (1; 0 turns it off) and can also be written in another place; the ground `studio` already has them. `flou_mouvement` is 0.5 there: `0` for particles sharp to the point. A camera, a bottle, a watch are made in a few lines, without a model:

```json
{ "id": "produit", "durationSec": 4, "narrationMode": "silent", "layers": [
  { "use": "scene-hdr", "props": {
    "fond": ["#07090c", "#020304", "#141a20"], "sol": "poli", "nettete": { "sur": [0, 1.1, 0.2], "flou": 0.4 },
    "lumieres": [{ "position": [3.4, 2, 2.2], "couleur": "#4fd0ff", "force": 1.1 }],
    "trajet": [{ "a": 0, "position": [-1.9, 1.7, 4.2], "regard": [0, 1.1, 0] }, { "a": 4, "position": [-0.6, 1.4, 2.6], "regard": [0, 1.1, 0] }],
    "objets": [
      { "nom": "appareil", "position": [0, 1.1, 0], "tourne": [90, 0, 0], "pose": false },
      { "nom": "objectif", "suit": "appareil", "cles": [{ "a": 0, "position": [0, 0.9, 0] }, { "a": 2, "position": [0, 0, 0] }] },
      { "forme": "profil", "profil": [[0, -0.36], [0.9, -0.36], [1, -0.26], [1, 0.1], [0.94, 0.17], [0, 0.17]], "carre": 0.78, "arrondi": 0.035, "matiere": "graphite", "suit": "appareil" },
      { "forme": "profil", "profil": [[0.63, 0.1], [0.63, 0.3], [0.6, 0.33], [0.47, 0.3], [0.46, 0.18], [0, 0.18]], "arrondi": 0.008, "matiere": "brosse", "suit": "objectif" },
      { "forme": "profil", "profil": [[0.44, 0.22], [0.3, 0.3], [0.14, 0.34], [0, 0.35]], "arrondi": 0.05, "matiere": "verre", "suit": "objectif" }
    ],
    "nuees": [{ "genre": "points", "forme": "nuage", "nombre": 400, "taille": 0.012, "grandeur": 0.05, "position": [0, 0.22, 0], "couleur": "#8feaff", "eclat": 0.8, "suit": "objectif" }]
  } } ] }
```

- **`profil`**: a line `[radius, height]`, from bottom to top, turned around the vertical axis. `carre` from 0 (round) to 1 (square with soft corners), `arrondi` softens the edges in metres. Without a softened edge, nothing shines.
- **Object materials**: `graphite`, `chrome`, `brosse` (metal brushed in circles), `laque`, `verre`. `rugosite` from 0 (mirror) to 1 in `{ "nom": "chrome", "rugosite": 0.3 }`. A strip of `lampe` with `lueur` draws a luminous outline.
- **`nom` and `suit`**: what follows an object moves and turns with it, swarms included. An object with a `nom` and without a `forme` is an invisible axis: that is what you turn. Parts that join make an exploded view.
- A third colour in `fond` is a glow in the middle: the dark object stands out from it.
- A detail every few centimetres (groove, ring, graduation in `traits`, logo engraved with `photo`) makes the object believable.

## Making it beautiful

- One subject, and real depth: a few large blurred points very close to the camera, dust far away.
- Two colours at most, plus a warm one for what must be looked at.
- Leave some black. If everything shines, nothing shines any more: an `eclat` of 0.4 to 1 for what surrounds, more than 1.5 for a single thing. A bright colour and too much brightness give white.
- Tight lines become a blot: 200 to 500 can be read, 1,500 cannot.
- The camera moves forward while the shape changes: that is what gives the weight.
