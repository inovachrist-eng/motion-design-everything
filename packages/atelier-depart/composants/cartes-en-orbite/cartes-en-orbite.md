---
nom: Cartes en orbite
type: composant
resume: Des photos ou objets qui tournent lentement en 3D autour d’un centre, celle dont on parle venant devant
mots: [3d, carrousel, galerie, orbite, photos, comparer]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

La carte `devant` vient face à la caméra au moment dit ; les autres restent visibles autour.

```json
{ "use": "cartes-en-orbite", "props": {
  "cartes": [{ "use": "image", "props": { "src": "$assets.a" } }, { "use": "image", "props": { "src": "$assets.b" } }, { "use": "image", "props": { "src": "$assets.c" } }],
  "etapes": [{ "a": 0, "devant": 0 }, { "a": 3.2, "devant": 2 }] } }
```

De trois à sept cartes. Se marie avec [[plans-en-profondeur]] posé derrière, en flou.
