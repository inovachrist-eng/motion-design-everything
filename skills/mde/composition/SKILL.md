---
name: mde-composition
description: Composition discipline for MDE v5 — 3-file DI tokens, safe zones, visual hierarchy, contrast, and multi-world act variety.
version: 1.0.0
---

# MDE Composition

- **3-file DI obligatoire** : personnaliser couleurs, polices et safe zones dans `tokens.mde.json`, jamais en dur dans le code du moteur.
- **Safe Zones strictes** : respecter `top/right/bottom/left` (défaut `64/96/64/96` sur 1920×1080) pour éviter tout chevauchement entre compteurs, badges et cartes.
- **Contraste WCAG AA minimum** : sur cartes sombres (`surfaceDark`), garantir une lisibilité nette du texte et des icônes ; sur photos, appliquer un scrim suffisant.
- **Variété d'actes** : alterner les mondes visuels (`paper-dot-grid`, photo Ken Burns, shader WebGL, `browser-tour`, `spatial-3d`) — éviter `VISUAL_MONOTONY`.
