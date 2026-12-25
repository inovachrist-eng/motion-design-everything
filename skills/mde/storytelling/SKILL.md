---
name: mde-storytelling
description: Narrative pacing, act structure, audio-first voiceover alignment, and anti-filler rules for MDE v5 videos.
version: 1.0.0
---

# MDE Storytelling

- **Zéro remplissage / zéro boucle** : chaque scène doit porter un titre et un voiceover uniques — aucun recyclage modulo de templates.
- **Zéro méta-texte à l'écran** : ne jamais afficher de consignes de prompt (`TODO`, `placeholder`, `rythme éditorial`, `MDE v5`).
- **Rythme respirant** : alterner Respiration (titre/photo), Punchline (stat/citation) et Schématique (arbre/pipeline/code) avec des beats de `3–8s`.
- **Densité vocale maîtrisée** : viser `<= 4.5 mots/s` pour laisser le temps à l'œil d'absorber la scène (surveillé par `TEXT_DENSITY_HIGH`).
- **Sous-titres opt-in** : garder `direction.captions: false` sauf demande explicite de l'utilisateur.
