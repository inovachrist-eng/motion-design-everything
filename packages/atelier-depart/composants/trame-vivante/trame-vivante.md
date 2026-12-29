---
nom: Trame vivante
type: composant
resume: Une grille de points traversée par une onde devient une photo ou une boule éclairée, puis couvre l'écran
nom-en: Living halftone
resume-en: A grid of dots crossed by a wave becomes a photo or a lit ball, then covers the screen
mots: [grille, points, trame, onde, vague, photo, image, demi-teinte, showreel, morph, grid, dots, wave, halftone, picture]
etat: essai
version: 1
besoin: [rythme, dessin, gestes]
conditions: Passer du simple au riche ; faire entrer une vraie photo ; relier deux scènes par une couleur
conditions-en: Going from simple to rich; bringing in a real photo; linking two scenes with a colour
limites: Une photo grise ou pleine de détails ne se lit pas en points : un visage, un objet seul
limites-en: A grey photo or one full of details does not read in dots: a face, a single object
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
preuve-en: Seen in the showreel v02, 1080p at 60 pictures per second, on 28 December 2026
origine: Motion Studio
---

With `grossit`, the screen ends in the colour `points`: give this same background to the next scene and the transition disappears.

```json
{"use": "trame-vivante", "props": {"image": "$assets.portrait", "colonnes": 72, "grossit": 2.4}}
```

See [[le-mot-est-l-acteur]].
