# Architecture MDE v5 (3-file DI)

## Séparation des responsabilités
- **`vision.mde.json`** : mode narratif (`documentary`, `keynote`, `product-demo`, `kinetic-editorial`), actes et direction globale.
- **`tokens.mde.json`** : palette (`canvas`, `surface`, `surfaceDark`, `ink`, `accent`, `success`, `warning`, `danger`, `connector`), typographies (`display`, `body`, `mono`), courbes de mouvement et `safeZone`.
- **`storyboard.mde.json`** : scènes séquentielles, `imports` (`assets`, `web`, `data`), `cues[]`, `background`, `transition` et `timeline`.

## Couches d'exécution
1. **Résolution** : `packages/artistique/src/resolver.ts` fusionne les 3 fichiers.
2. **Validation** : `packages/artistique/src/validate.ts` (`validateMdeStrict`) bloque les régressions avant rendu.
3. **Compilation HTML** : `packages/artistique/src/compiler.ts` (Tailwind v4 + Shiki + SVG + GSAP + WebGL).
4. **Rendu déterministe** : `scripts/render-artistique.mjs` capture via Chrome CDP (`window.seekTo(t)`) et assemble avec FFmpeg (`xfade` + `sidechaincompress`).
5. **QA** : `scripts/contact-sheet.mjs`, `scripts/inspect-dom.mjs` et `scripts/audit-mp4.mjs`.
