---
nom: Mots portés par la voix
type: composant
resume: Une phrase dont chaque mot naît quand la voix le dit, avec un mot fort mis en couleur
mots: [titre, texte, typographie, voix, synchro, phrase]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

`moments` donne la seconde de chaque mot. Avec une voix : `"$voice.pain"`, un par mot. Sans voix, ils se suivent toutes les 0,09 s.

```json
{ "use": "mots-portes-par-la-voix", "place": "centre", "props": { "phrase": "Le pain respire", "fort": "respire", "taille": 150 } }
```

Une phrase courte : sept mots au plus. Voir [[la-voix-commande]].
