---
nom: Dessin
type: script
resume: Dessiner sur une toile des objets décrits par des tracés, une fois ou des milliers de fois
mots: [canvas, svg, trace, forme, objet, lueur]
etat: essai
version: 1
origine: Motion Studio
---

Un objet est une liste de tracés SVG dans un carré de 100 × 100 : `[{ "d": "M50 10 L90 90 L10 90 Z", "couleur": "#e8b04a" }]`. Avec `trait` et `epaisseur` pour un contour.

- `useToile((ctx, l, h) => …)` : une toile plein cadre redessinée à chaque image.
- `dessiner`, `empreinte` puis `poser` : un objet, ou des milliers sans ralentir.
- `lueur`, `melange`, `sort` : lumière, couleur intermédiaire, hasard toujours identique.

Va avec [[rythme]].
