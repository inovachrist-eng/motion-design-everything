---
nom: Carton
type: composant
resume: Une couleur avale l'image et un à cinq mots la remplissent, le temps d'une phrase à retenir
mots: [carton, plein-ecran, titre, mot, transition, couleur, chapitre, phrase, impact, slogan]
etat: essai
version: 1
besoin: [rythme, polices]
origine: Motion Studio
---

```json
{ "use": "carton", "props": { "mots": "Deux heures\ngagnées", "debut": 0.6, "fin": 2.8, "depart": { "x": 0.5, "y": 0.55 } } }
```

- Deux ou trois par minute au plus. Entre deux plans de [[presentateur]], il cache aussi une coupe.
- Il part au moment où la voix dit le premier mot : `"debut": "$voice.deux"`.
- Pendant ce temps, [[sous-titres]] se tait : `cacher`.
