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

```tsx
<PlansEnProfondeur t={t} duree={6} plans={[
  { z: 800, contenu: <Photo src={MDE.media.rue} /> },
  { z: 260, flou: 1, contenu: <h1>1997</h1> },
  { z: 0, flou: 5, contenu: <img src={MDE.media.premierPlan} /> },
]} />
```

Trois plans suffisent. Le fond doit être une vraie image : voir [[de-vraies-images]]. Le texte se pose bien entre deux plans, avec [[mots-portes-par-la-voix]].
