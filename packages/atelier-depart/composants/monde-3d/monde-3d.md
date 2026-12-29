---
nom: Monde 3D
type: composant
resume: Un lieu en vraie 3D filmé par une caméra, en une ligne de JSON : désert, temple, pyramides, statue, ville, montagnes, mer ou studio de produit, à l'aube, le jour, le soir ou la nuit
nom-en: 3D world
resume-en: A place in real 3D filmed by a camera, in one line of JSON: desert, temple, pyramids, statue, city, mountains, sea or product studio, at dawn, by day, in the evening or at night
mots: [3d, camera, decor, lieu, paysage, ville, desert, montagne, mer, temple, pyramide, statue, studio, produit, nuit, soir, cinema, setting, place, landscape, city, mountain, sea, pyramid, product, night, evening]
etat: essai
version: 1
conditions: situer un lieu sans photo, ou poser un produit sur un socle ; cinq à huit secondes
conditions-en: situate a place without a photo, or place a product on a pedestal; five to eight seconds
limites: lieux inventés, jamais présentés comme un vrai endroit ; 60 à 370 ms par image sur un petit PC
limites-en: invented places, never presented as a real location; 60 to 370 ms per picture on a small PC
preuve: huit lieux dessinés et regardés au banc d'essai le 28 décembre 2026, de 8 à 51 % plus rapides que la première version
preuve-en: eight places drawn and looked at on the test bench on 28 December 2026, 8 to 51% faster than the first version
origine: Motion Studio
---

For a place in 3D, take `scene-3d` first (page `mde/scene-3d` of the method): same settings, three times faster, richer. `monde-3d` stays for a machine where the 3D engine does not start, or for a place in a corner of the picture.

Choose a place, a time of day, a movement. Nothing else to write.

```json
{ "use": "monde-3d", "props": { "lieu": "ville", "moment": "nuit", "camera": "avance" } }
```

With words on top, in layers:

```json
"layers": [
  { "use": "monde-3d", "props": { "lieu": "montagnes", "moment": "aube", "camera": "monte" } },
  { "use": "mots-portes-par-la-voix", "place": "bas", "props": { "phrase": "Tout commence ici" } }
]
```

A product, an app or a photo on its pedestal:

```json
{ "use": "monde-3d", "props": { "lieu": "studio", "moment": "jour", "camera": "tourne", "image": "$assets.capture", "couleur": "#2f6f5e" } }
```

## What looks good

- Only one 3D scene in three or four: 3D situates, a photo or a face tells the story. See [[de-vraies-images]].
- Change the movement from one scene to the next: `avance` enters a story, `monte` reveals, `longe` accompanies, `recule` concludes.
- `soir` and `aube` give the most beautiful shadows. `nuit` lights the windows of the city and the lamp of the temple.
- Five to eight seconds per scene. Text sits well with [[mots-portes-par-la-voix]].
- To write your own matter, `peinture.tsx` paints a whole picture with a shader: see [[photo-eclairee]] and [[signes-graves]].

## Limits

- For an almost still setting, a photo in [[plans-en-profondeur]] is ten times faster.
- The places are invented. For a real location, show a real photo.
