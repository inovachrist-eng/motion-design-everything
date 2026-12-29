---
nom: Onde sonore
type: composant
resume: Le vrai dessin d'une voix ou d'une musique, qui bouge avec ce qu'on entend, en ligne ou en cercle
nom-en: Sound wave
resume-en: The real drawing of a voice or of music, which moves with what is heard, in a line or in a circle
mots: [son, onde, audio, voix, musique, podcast, micro, volume, egaliseur, vibration, ecouter, sound, wave, voice, music, microphone, equaliser, listen]
etat: essai
version: 1
besoin: [rythme]
conditions: le fichier -onde.json rendu par project_prepare_video, posé dans imports.data
conditions-en: the -onde.json file returned by project_prepare_video, placed in imports.data
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#17120f" } },
  { "use": "onde-sonore", "props": { "onde": { "parSeconde": 10, "hauteurs": [0.1, 0.5, 0.9, 0.4, 0.7, 1, 0.3, 0.6, 0.8, 0.2, 0.5, 0.9, 0.3, 0.7, 0.4, 0.9, 0.6, 0.2, 0.8, 0.5, 0.3, 0.8, 0.6, 1, 0.4, 0.2, 0.7, 0.9, 0.5, 0.1] }, "forme": "ligne" } }
] }
```

- When the subject is the sound, or when the person is not in the picture. Not as decoration.
- `cercle` around the `bulle` of [[presentateur]]: same `x` and `y`, a `rayon` a little larger.
