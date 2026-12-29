---
nom: Sous-titres
type: composant
resume: Les mots de la voix, écrits au moment où elle les dit, par petits groupes, le mot du moment en couleur
mots: [sous-titre, texte, parole, voix, mot, karaoke, legende, tiktok, reel, short, captions, direct]
etat: essai
version: 1
besoin: [rythme, polices]
conditions: une transcription dans imports.data, celle que rend project_prepare_video
limites: sans transcription, rien ne s'affiche ; des mots répartis sans écoute tombent à un dixième de seconde près, parfois à une demi-seconde
origine: Motion Studio
---

```json
{ "use": "sous-titres", "props": { "forts": ["temps", "voix"], "accent": "#ffd23f" } }
```

- Le dernier calque de la scène, devant tout.
- `forts` : deux ou trois mots par scène, pas plus. Si tout est fort, rien ne l'est.
- `cacher` dès que l'écran écrit déjà la même phrase : on ne lit pas deux fois.
- Avec [[presentateur]]. Pour une phrase entière qui se construit, [[mots-portes-par-la-voix]].
