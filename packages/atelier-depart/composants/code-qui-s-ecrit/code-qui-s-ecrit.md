---
nom: Code qui s'écrit
type: composant
resume: Du vrai code coloré qui s'écrit dans l'espace, puis la ligne qui compte avance pendant que le reste recule
nom-en: Code that writes itself
resume-en: Real coloured code that writes itself in space, then the line that counts moves forward while the rest steps back
mots: [code, programme, terminal, developpeur, fonction, script, ecran, tutoriel, langage, rust, python, javascript, ligne, program, developer, function, screen, tutorial, language, line, typing]
etat: essai
version: 1
besoin: [rythme]
conditions: fond sombre ou couleurs changées ; douze lignes au plus, cinquante signes par ligne
conditions-en: dark background or changed colours; twelve lines at most, fifty characters per line
limites: colore à l'œil, sans analyser le langage ; une remarque sur plusieurs lignes n'est pas reconnue
limites-en: colours by eye, without analysing the language; a comment over several lines is not recognised
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#141a22", "vers": "#07090d", "angle": 160 } },
  { "use": "code-qui-s-ecrit", "props": { "code": "const film = prepare('moi.mp4');\nfilm.enleve('blancs');\nfilm.garde('voix');", "regards": [{ "a": 3, "lignes": [2] }] } }
] }
```

- Show three to six lines, the ones being talked about. A whole file cannot be read.
- `regards` when the voice names the line: `"a": "$voice.blancs"`.
- Beside [[presentateur]]: `"x": 0.46, "largeur": 0.5`.
- The code comes from the real project; code invented for the example is declared.
