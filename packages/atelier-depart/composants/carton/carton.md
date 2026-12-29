---
nom: Carton
type: composant
resume: Une couleur avale l'image et un à cinq mots la remplissent, le temps d'une phrase à retenir
nom-en: Title card
resume-en: A colour swallows the picture and one to five words fill it, for the time of a sentence to remember
mots: [carton, plein-ecran, titre, mot, transition, couleur, chapitre, phrase, impact, slogan, title card, full-screen, title, word, colour, chapter, sentence]
etat: essai
version: 1
besoin: [rythme, polices]
origine: Motion Studio
---

```json
{ "use": "carton", "props": { "mots": "Deux heures\ngagnées", "debut": 0.6, "fin": 2.8, "depart": { "x": 0.5, "y": 0.55 } } }
```

- Two or three per minute at most. Between two shots of [[presentateur]], it also hides a cut.
- It starts when the voice says the first word: `"debut": "$voice.deux"`.
- Meanwhile, [[sous-titres]] keeps quiet: `cacher`.
