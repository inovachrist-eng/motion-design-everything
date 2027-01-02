---
nom: Gestes
type: script
resume: Vrai flou de mouvement, chocs, écrasements, hasard toujours pareil et mise en place d'un mot lettre par lettre
nom-en: Gestures
resume-en: Real motion blur, shocks, squashes, randomness that is always the same and layout of a word letter by letter
mots: [flou, mouvement, choc, hasard, graine, lettre, kinetic, blur, movement, shock, random, seed, letter]
etat: essai
version: 1
besoin: [drawing]
origine: Motion Studio
---

- `flou(ctx, t, dessin, pas, obturateur)`: draws the picture at several moments and blends them. 10 to 12 steps for a quick gesture, 1 when nothing moves.
- `composer(ctx, texte, taille, { police, poids, largeur, serre }, cadre)`: the place of each letter, centered around 0. `serre` is a **fraction of font size** (em-like multiplier, default `0.004`), not pixels (`letterSpacing = "${serre * px}px"`). `lettre(ctx, l, trait)` draws it, foot at `(0, 0)` and **requires `ctx.textAlign === 'left'`**.
- `tombe`, `mou`, `coup`: a fall, a squash that calms down, a hit that drops back.
- `aleatoire(graine)`: randomness that always gives the same picture. `Math.random` is forbidden in a film.
