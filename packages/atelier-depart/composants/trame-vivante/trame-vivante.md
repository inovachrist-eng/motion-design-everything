---
nom: Trame vivante
type: composant
resume: Une grille de points traversée par une onde devient une photo ou une boule éclairée, puis couvre l'écran
mots: [grille, points, trame, onde, vague, photo, image, demi-teinte, showreel, morph]
etat: essai
version: 1
besoin: [rythme, dessin, gestes]
conditions: Passer du simple au riche ; faire entrer une vraie photo ; relier deux scènes par une couleur
limites: Une photo grise ou pleine de détails ne se lit pas en points : un visage, un objet seul
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
origine: Motion Studio
---

Avec `grossit`, l'écran finit dans la couleur `points` : donne ce même fond à la scène suivante et le passage disparaît.

```json
{"use": "trame-vivante", "props": {"image": "$assets.portrait", "colonnes": 72, "grossit": 2.4}}
```

Voir [[le-mot-est-l-acteur]].
