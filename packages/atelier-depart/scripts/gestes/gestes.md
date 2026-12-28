---
nom: Gestes
type: script
resume: Vrai flou de mouvement, chocs, écrasements, hasard toujours pareil et mise en place d'un mot lettre par lettre
mots: [flou, mouvement, choc, hasard, graine, lettre, kinetic]
etat: essai
version: 1
besoin: [dessin]
origine: Motion Studio
---

- `flou(ctx, t, dessin, pas, obturateur)` : dessine l'image à plusieurs instants et les mêle. 10 à 12 pas pour un geste vif, 1 quand rien ne bouge.
- `composer(ctx, texte, taille, { police, largeur }, cadre)` : la place de chaque lettre ; `lettre(ctx, l)` la dessine, pied à (0, 0).
- `tombe`, `mou`, `coup` : une chute, un écrasement qui se calme, un coup qui retombe.
- `aleatoire(graine)` : du hasard qui donne toujours la même image. `Math.random` est interdit dans un film.
