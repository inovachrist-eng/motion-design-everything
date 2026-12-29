---
nom: Dessin
type: script
resume: Dessiner sur une toile des objets décrits par des tracés, une fois ou des milliers de fois
nom-en: Drawing
resume-en: Drawing on a canvas objects described by paths, once or thousands of times
mots: [canvas, svg, trace, forme, objet, lueur, drawing, path, shape, object, glow]
etat: essai
version: 1
origine: Motion Studio
---

An object is a list of SVG paths in a square of 100 × 100: `[{ "d": "M50 10 L90 90 L10 90 Z", "couleur": "#e8b04a" }]`. With `trait` and `epaisseur` for an outline.

- `useToile((ctx, l, h) => …)`: a full-frame canvas redrawn at each picture.
- `dessiner`, `empreinte` then `poser`: one object, or thousands without slowing down.
- `lueur`, `melange`, `sort`: light, intermediate colour, randomness that is always identical.

Goes with [[rythme]].
