---
nom: Cartes en orbite
type: composant
resume: Des photos ou objets qui tournent lentement en 3D autour d’un centre, celle dont on parle venant devant
nom-en: Cards in orbit
resume-en: Photos or objects that turn slowly in 3D around a centre, the one being talked about coming to the front
mots: [3d, carrousel, galerie, orbite, photos, comparer, carousel, gallery, orbit, compare]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

The card `devant` comes to face the camera at the given moment; the others stay visible around it.

```json
{ "use": "cartes-en-orbite", "props": {
  "cartes": [{ "use": "image", "props": { "src": "$assets.a" } }, { "use": "image", "props": { "src": "$assets.b" } }, { "use": "image", "props": { "src": "$assets.c" } }],
  "etapes": [{ "a": 0, "devant": 0 }, { "a": 3.2, "devant": 2 }] } }
```

From three to seven cards. Goes well with [[plans-en-profondeur]] placed behind, blurred.
