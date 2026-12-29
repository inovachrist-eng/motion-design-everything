---
nom: Tunnel de formes
type: composant
resume: Un zoom sans fin dans des formes emboîtées, avec des mots qui frappent et un éclat de couleurs
nom-en: Tunnel of shapes
resume-en: An endless zoom into nested shapes, with words that strike and a burst of colours
mots: [tunnel, zoom, infini, transition, passage, vitesse, glitch, showreel, puits, infinite, speed, shapes, well]
etat: essai
version: 1
besoin: [rythme, dessin, gestes, polices]
conditions: Une accélération, un passage entre deux mondes, deux ou trois mots très courts
conditions-en: An acceleration, a passage between two worlds, two or three very short words
limites: Donne le vertige au-delà de quatre secondes. Pas plus de trois mots
limites-en: Causes dizziness beyond four seconds. No more than three words
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
preuve-en: Seen in the showreel v02, 1080p at 60 pictures per second, on 28 December 2026
origine: Motion Studio
---

To go from one scene to the next: last layer of the first one with `ouvre`, then the same tunnel in the next with a negative `debut` equal to the time already spent.

```json
{"use": "tunnel-de-formes", "props": {"mots": [{"mot": "DESIGN", "a": 0.2}, {"mot": "CODE", "a": 1.1}]}}
```

See [[le-mot-est-l-acteur]].
