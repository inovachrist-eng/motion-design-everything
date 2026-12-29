---
nom: Plans en profondeur
type: composant
resume: Une photo et des plans découpés à des distances différentes : la caméra avance et donne un vrai relief 2,5D
nom-en: Layers in depth
resume-en: A photo and cut-out layers at different distances: the camera moves forward and gives a real 2.5D relief
mots: [2.5d, parallaxe, camera, photo, profondeur, decor, parallax, depth, layers, setting]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

The camera moves forward during the whole scene. Each layer has a distance `z` (0 in the foreground, 900 very far): the gap makes the relief.

```json
{ "use": "plans-en-profondeur", "props": { "plans": [
  { "z": 800, "contenu": { "use": "image", "props": { "src": "$assets.rue" } } },
  { "z": 260, "contenu": { "use": "mots-portes-par-la-voix", "place": "centre", "props": { "phrase": "1997", "taille": 320 } } },
  { "z": 0, "flou": 5, "contenu": { "use": "image", "props": { "src": "$assets.premierPlan" } } }
] } }
```

Three layers are enough. The background must be a real image: see [[de-vraies-images]]. Text sits well between two layers, with [[mots-portes-par-la-voix]].
