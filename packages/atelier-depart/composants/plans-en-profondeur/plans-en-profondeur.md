---
nom: Plans en profondeur
type: composant
resume: Une photo et des plans découpés à des distances différentes : la caméra avance et donne un vrai relief 2,5D
mots: [2.5d, parallaxe, camera, photo, profondeur, decor]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

La caméra avance pendant toute la scène. Chaque plan a une distance `z` (0 au premier plan, 900 très loin) : l'écart fait le relief.

```json
{ "use": "plans-en-profondeur", "props": { "plans": [
  { "z": 800, "contenu": { "use": "image", "props": { "src": "$assets.rue" } } },
  { "z": 260, "contenu": { "use": "mots-portes-par-la-voix", "place": "centre", "props": { "phrase": "1997", "taille": 320 } } },
  { "z": 0, "flou": 5, "contenu": { "use": "image", "props": { "src": "$assets.premierPlan" } } }
] } }
```

Trois plans suffisent. Le fond doit être une vraie image : voir [[de-vraies-images]]. Le texte se pose bien entre deux plans, avec [[mots-portes-par-la-voix]].
