---
nom: Code qui s'écrit
type: composant
resume: Du vrai code coloré qui s'écrit dans l'espace, puis la ligne qui compte avance pendant que le reste recule
mots: [code, programme, terminal, developpeur, fonction, script, ecran, tutoriel, langage, rust, python, javascript, ligne]
etat: essai
version: 1
besoin: [rythme]
conditions: fond sombre ou couleurs changées ; douze lignes au plus, cinquante signes par ligne
limites: colore à l'œil, sans analyser le langage ; une remarque sur plusieurs lignes n'est pas reconnue
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#141a22", "vers": "#07090d", "angle": 160 } },
  { "use": "code-qui-s-ecrit", "props": { "code": "const film = prepare('moi.mp4');\nfilm.enleve('blancs');\nfilm.garde('voix');", "regards": [{ "a": 3, "lignes": [2] }] } }
] }
```

- Montre trois à six lignes, celles dont on parle. Un fichier entier ne se lit pas.
- `regards` quand la voix nomme la ligne : `"a": "$voice.blancs"`.
- À côté de [[presentateur]] : `"x": 0.46, "largeur": 0.5`.
- Le code vient du vrai projet ; un code inventé pour l'exemple se dit.
