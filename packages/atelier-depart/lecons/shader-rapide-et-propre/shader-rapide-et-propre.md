---
nom: Un shader rapide et propre
type: lecon
resume: Dessiner un décor 3D point par point sans carte graphique puissante : ce qui accélère vraiment, et ce qui abîme l'image
nom-en: A fast, clean shader
resume-en: Drawing a 3D setting point by point without a powerful graphics card: what really speeds it up, and what damages the picture
mots: [shader, webgl, raymarching, vitesse, lent, optimiser, 3d, blocs, brume, montagne, speed, slow, optimise, blocks, haze, mountain]
etat: valide
version: 1
conditions: une scène calculée par rayons dans une page (WebGL2), sur une puce graphique intégrée
conditions-en: a scene computed with rays in a page (WebGL2), on an integrated graphics chip
limites: mesuré sur un seul PC (Core i5-7300U, HD 620) ; un décor presque fixe va encore plus vite en photo et en plans
limites-en: measured on a single PC (Core i5-7300U, HD 620); an almost still setting is even faster with a photo and layers
preuve: banc d'essai du 27 et 28 décembre 2026, neuf scènes, de 8 à 51 % de temps en moins ; ressemblance de 0,947 à 0,999, désert à regarder de près
preuve-en: test bench of 27 and 28 December 2026, nine scenes, 8 to 51% less time; likeness from 0.947 to 0.999, desert to be looked at closely
origine: Motion Studio
---

**What speeds it up**

1. A first pass eight times smaller finds the free distance; the large pass starts from there. It is the biggest gain.
2. Bound the scene: above the highest summit, return the distance down to it.
3. Repeat an object by its cell (`floor`) instead of testing twenty, and stay careful at the edge of the cell.
4. Fewer steps in the shadows, a maximum distance per place.

**What damages the picture**

- Blocks on the slopes: relief too steep for the chosen step. Soften the slope, and only then lower `prudence`.
- A washed-out landscape: the haze. At 100 m, 0.003 lets things show, 0.007 erases.
- A relief in the wrong place: the position turned inside the noise loop. Compute what depends on the place **before** the loop.

The code that applies all this: [[monde-3d]]. Measure with `scripts/bench-3d.mjs` before keeping a change.
