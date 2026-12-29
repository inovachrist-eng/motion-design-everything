---
nom: Mot qui agit
type: composant
resume: Un mot en vraie police qui joue son sens : il claque, tombe, se coupe, s'étire, tourne ou sort du sol, avec un vrai flou
nom-en: Word that acts
resume-en: A word in a real typeface that plays its meaning: it slams, falls, gets cut, stretches, spins or rises from the ground, with a real blur
mots: [mot, titre, typographie, cinetique, lettre, showreel, claquer, couper, tourner, etirer, tomber, word, title, typography, kinetic, letter, slam, cut, spin, stretch, fall]
etat: essai
version: 1
besoin: [rythme, dessin, gestes, polices]
conditions: Un mot à la fois, une à deux secondes, l'impact sur un temps de la musique
conditions-en: One word at a time, one to two seconds, the impact on a beat of the music
limites: Une phrase entière : prendre mots-portes-par-la-voix. Au-delà de dix lettres, le mot devient petit
limites-en: A whole sentence: take mots-portes-par-la-voix. Beyond ten letters, the word becomes small
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
preuve-en: Seen in the showreel v02, 1080p at 60 pictures per second, on 28 December 2026
origine: Motion Studio
---

Choose the gesture from the word, never the reverse: WEIGHT slams, STRETCH stretches. A word that moves without a reason is tiring.

- The impact is at `debut`; the slam (`claque`) starts 0.16 s before. The background must already be there.
- Two words in a row: two different gestures, two different backgrounds.
- In a component of yours: `import { dessinerMot } from './atelier/mot-qui-agit/mot-qui-agit.tsx'`.

```json
{"use": "mot-qui-agit", "props": {"mot": "SLICE", "geste": "coupe", "debut": 0.47, "fond": "#17130f", "couleur": "#f6eddc"}}
```

See [[le-mot-est-l-acteur]].
