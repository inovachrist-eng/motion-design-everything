---
nom: Onde sonore
type: composant
resume: Le vrai dessin d'une voix ou d'une musique, qui bouge avec ce qu'on entend, en ligne ou en cercle
mots: [son, onde, audio, voix, musique, podcast, micro, volume, egaliseur, vibration, ecouter]
etat: essai
version: 1
besoin: [rythme]
conditions: le fichier -onde.json rendu par project_prepare_video, posé dans imports.data
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#17120f" } },
  { "use": "onde-sonore", "props": { "onde": { "parSeconde": 10, "hauteurs": [0.1, 0.5, 0.9, 0.4, 0.7, 1, 0.3, 0.6, 0.8, 0.2, 0.5, 0.9, 0.3, 0.7, 0.4, 0.9, 0.6, 0.2, 0.8, 0.5, 0.3, 0.8, 0.6, 1, 0.4, 0.2, 0.7, 0.9, 0.5, 0.1] }, "forme": "ligne" } }
] }
```

- Quand le sujet est le son, ou quand la personne n'est pas à l'image. Pas en décor.
- `cercle` autour de la `bulle` de [[presentateur]] : mêmes `x` et `y`, un `rayon` un peu plus grand.
