# ADR-001 : Évolution incrémentale du Creative IR plutôt que réécriture monolithique

- **Statut** : Accepté
- **Date** : 2026-12-25

## Contexte
L'audit externe compare MDE v5 à des moteurs natifs très différents : `genmotion` (workers Skia + Creative IR) et `lumina` (compositeur UI GPU en Rust). La tentation serait de réécrire le moteur en Rust ou Skia.

## Décision
**Conserver le cœur TypeScript/Node 24 + Chrome CDP + FFmpeg** et faire évoluer le format `.mde.json` v5 de manière incrémentale en important uniquement les primitives à forte valeur (`physics.ts`, `contact-sheet.mjs`, `TEXT_DENSITY_HIGH`, alignement audio-tail).

## Conséquences
- **Positives** : zéro régression sur Tailwind v4, Shiki, Playwright, Three.js, `simple-icons` et la CI GitHub Actions ; coût de maintenance maîtrisé sur CPU 2C/4T.
- **Compromis** : le rendu reste borné par la vitesse de capture Chromium pour les scènes WebGL/DOM lourdes, compensée par le cache SHA-256 et les profils `draft`/`preview`/`production`.
