---
nom: Un shader rapide et propre
type: lecon
resume: Dessiner un décor 3D point par point sans carte graphique puissante : ce qui accélère vraiment, et ce qui abîme l'image
mots: [shader, webgl, raymarching, vitesse, lent, optimiser, 3d, blocs, brume, montagne]
etat: valide
version: 1
conditions: une scène calculée par rayons dans une page (WebGL2), sur une puce graphique intégrée
limites: mesuré sur un seul PC (Core i5-7300U, HD 620) ; un décor presque fixe va encore plus vite en photo et en plans
preuve: banc d'essai du 27 et 28 décembre 2026, neuf scènes, de 8 à 51 % de temps en moins ; ressemblance de 0,947 à 0,999, désert à regarder de près
origine: Motion Studio
---

**Ce qui accélère**

1. Une première passe huit fois plus petite trouve la distance libre ; la grande passe part de là. C'est le plus gros gain.
2. Borner la scène : au-dessus du plus haut sommet, rendre la distance jusqu'à lui.
3. Répéter un objet par sa case (`floor`) au lieu d'en tester vingt, et rester prudent au bord de la case.
4. Moins de pas dans les ombres, une distance maximale par lieu.

**Ce qui abîme l'image**

- Des blocs sur les pentes : relief trop raide pour le pas choisi. Adoucir la pente, puis seulement baisser `prudence`.
- Un paysage délavé : la brume. À 100 m, 0,003 laisse voir, 0,007 efface.
- Un relief au mauvais endroit : la position a tourné dans la boucle du bruit. Calculer ce qui dépend du lieu **avant** la boucle.

Le code qui applique tout cela : [[monde-3d]]. Mesurer avec `scripts/bench-3d.mjs` avant de garder un changement.
