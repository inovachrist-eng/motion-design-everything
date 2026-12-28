---
nom: Tunnel de formes
type: composant
resume: Un zoom sans fin dans des formes emboîtées, avec des mots qui frappent et un éclat de couleurs
mots: [tunnel, zoom, infini, transition, passage, vitesse, glitch, showreel, puits]
etat: essai
version: 1
besoin: [rythme, dessin, gestes, polices]
conditions: Une accélération, un passage entre deux mondes, deux ou trois mots très courts
limites: Donne le vertige au-delà de quatre secondes. Pas plus de trois mots
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
origine: Motion Studio
---

Pour passer d'une scène à l'autre : dernier calque de la première avec `ouvre`, puis même tunnel dans la suivante avec un `debut` négatif égal au temps déjà passé.

```json
{"use": "tunnel-de-formes", "props": {"mots": [{"mot": "DESIGN", "a": 0.2}, {"mot": "CODE", "a": 1.1}]}}
```

Voir [[le-mot-est-l-acteur]].
