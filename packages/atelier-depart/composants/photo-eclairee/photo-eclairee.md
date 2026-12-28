---
nom: Photo éclairée
type: composant
resume: Une vraie photo dans le noir, qu'une bougie, la lune ou le jour découvre peu à peu : l'image fixe devient un plan de cinéma
mots: [photo, lampe, lumiere, bougie, nuit, archive, statue, visage, objet, musee, documentaire, reveler]
etat: essai
version: 1
besoin: [monde-3d, rythme]
conditions: une photo nette, de 1600 pixels de large au moins, avec un sujet clair ; pour un objet, une archive, un lieu, un visage
limites: ne sépare pas les plans ; une photo déjà en contre-jour ou très sombre reste illisible ; demande WebGL2
preuve: technique tirée de « Dark in Nubia », rendu et regardé le 27 décembre 2026
origine: Motion Studio
---

```json
{ "use": "photo-eclairee", "props": { "image": "$assets.rue", "lampe": "bougie", "de": "bas-gauche", "vers": "centre" } }
```

- La lumière finit sur ce que la phrase nomme. Une seule idée : la trouver dans le noir.
- `lune` retire presque toute la couleur : des photos de sources différentes paraissent du même film. Voir [[une-lumiere-relie-tout]].
- Pour un lieu avec de la profondeur, préférer [[plans-en-profondeur]]. Pour le choix de la photo, [[de-vraies-images]].
