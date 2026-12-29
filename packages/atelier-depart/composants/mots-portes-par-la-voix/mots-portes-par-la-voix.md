---
nom: Mots portés par la voix
type: composant
resume: Une phrase dont chaque mot naît quand la voix le dit, avec un mot fort mis en couleur
nom-en: Words carried by the voice
resume-en: A sentence whose every word is born when the voice says it, with one strong word in colour
mots: [titre, texte, typographie, voix, synchro, phrase, title, text, typography, voice, sync, sentence]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

`moments` gives the second of each word. With a voice: `"$voice.pain"`, one per word. Without a voice, they follow each other every 0.09 s.

```json
{ "use": "mots-portes-par-la-voix", "place": "centre", "props": { "phrase": "Le pain respire", "fort": "respire", "taille": 150 } }
```

A short sentence: seven words at most. See [[la-voix-commande]].
