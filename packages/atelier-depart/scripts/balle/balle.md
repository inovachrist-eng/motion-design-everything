---
nom: Balle
type: script
resume: Une boule lisse et éclairée, son ombre au sol, son écrasement : un personnage qui peut traverser tout un film
mots: [balle, boule, sphere, rebond, personnage, ombre]
etat: essai
version: 1
besoin: [dessin]
origine: Motion Studio
---

`balle(ctx, x, y, rayon, couleur, sol, ecrase)`, `ombreAuSol(ctx, x, sol, rayon, hauteur)`, `saut(t, de, a)`. Le rebond va avec `mou` de [[gestes]] pour l'écrasement.

L'ombre grandit et pâlit quand la balle monte : c'est elle qui donne la hauteur.
