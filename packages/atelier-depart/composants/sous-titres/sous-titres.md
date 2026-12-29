---
nom: Sous-titres
type: composant
resume: Les mots de la voix, écrits au moment où elle les dit, par petits groupes, le mot du moment en couleur
nom-en: Subtitles
resume-en: The words of the voice, written at the moment it says them, in small groups, the current word in colour
mots: [sous-titre, texte, parole, voix, mot, karaoke, legende, tiktok, reel, short, captions, direct, subtitle, text, speech, voice, word, live]
etat: essai
version: 1
besoin: [rythme, polices]
conditions: une transcription dans imports.data, celle que rend project_prepare_video
conditions-en: a transcription in imports.data, the one project_prepare_video returns
limites: sans transcription, rien ne s'affiche ; des mots répartis sans écoute tombent à un dixième de seconde près, parfois à une demi-seconde
limites-en: without a transcription, nothing is displayed; words spread without listening fall within a tenth of a second, sometimes half a second
origine: Motion Studio
---

```json
{ "use": "sous-titres", "props": { "forts": ["temps", "voix"], "accent": "#ffd23f" } }
```

- The last layer of the scene, in front of everything.
- `forts`: two or three words per scene, no more. If everything is strong, nothing is.
- `cacher` as soon as the screen already writes the same sentence: people do not read twice.
- With [[presentateur]]. For a whole sentence that builds up, [[mots-portes-par-la-voix]].
