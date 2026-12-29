---
nom: Polices
type: script
resume: Quatre vraies polices libres embarquées : une variable pour les grands mots, une pour lire, une de livre, une de machine
nom-en: Typefaces
resume-en: Four real free typefaces included: a variable one for big words, one for reading, one from books, one of a machine
mots: [police, typographie, lettre, variable, bricolage, inter, garamond, mono, chasse fixe, code, font, typeface, typography, letter, monospace]
etat: essai
version: 1
besoin: []
licence: OFL-1.1
origine: Motion Studio
---

`AFFICHE` (Bricolage Grotesque: weight 200 to 800, width 75 to 100), `TEXTE` (Inter bold), `LIVRE` (EB Garamond bold), `MONO` (JetBrains Mono: weight 100 to 800, for code, a device, numbers that run without moving). Call `usePolices()` in the component: the picture waits for the font.

The same ones on every computer, unlike Bahnschrift or Segoe UI, which exist only on Windows. Another one: put the .woff2 in `medias/`, import it and do as in `polices.ts`.
