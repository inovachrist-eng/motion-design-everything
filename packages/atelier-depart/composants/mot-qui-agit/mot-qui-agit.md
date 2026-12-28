---
nom: Mot qui agit
type: composant
resume: Un mot en vraie police qui joue son sens : il claque, tombe, se coupe, s'étire, tourne ou sort du sol, avec un vrai flou
mots: [mot, titre, typographie, cinetique, lettre, showreel, claquer, couper, tourner, etirer, tomber]
etat: essai
version: 1
besoin: [rythme, dessin, gestes, polices]
conditions: Un mot à la fois, une à deux secondes, l'impact sur un temps de la musique
limites: Une phrase entière : prendre mots-portes-par-la-voix. Au-delà de dix lettres, le mot devient petit
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
origine: Motion Studio
---

Choisis le geste d'après le mot, jamais l'inverse : WEIGHT claque, STRETCH s'étire. Un mot qui bouge sans raison fatigue.

- L'impact est à `debut` ; « claque » commence 0,16 s avant. Le fond doit déjà être là.
- Deux mots de suite : deux gestes différents, deux fonds différents.
- Dans un composant à toi : `import { dessinerMot } from './atelier/mot-qui-agit/mot-qui-agit.tsx'`.

```json
{"use": "mot-qui-agit", "props": {"mot": "SLICE", "geste": "coupe", "debut": 0.47, "fond": "#17130f", "couleur": "#f6eddc"}}
```

Voir [[le-mot-est-l-acteur]].
