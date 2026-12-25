# Comparaison architecturale

| Axe | MDE v5 | Modèles externes notables | Leçon retenue pour MDE |
|---|---|---|---|
| **Représentation** | 3-file DI (`vision` + `tokens` + `storyboard`) + `SceneGraph` | Genmotion (`Creative IR`), HyperFrames (DOM+GSAP) | Conserver la compatibilité `.mde.json` et enrichir incrémentalement les primitives (`physics.ts`, `validate.ts`) — **ADR-001**. |
| **Découverte IA** | `skills/registry.json` + MCP | givemotion (`llms.txt`), HyperFrames (`references/`) | Ajouter un `llms.txt` racine (< 50 lignes) + ressource `motion://llms.txt` + hub modulaire `skills/mde/` — **ADR-002**. |
| **Boucle de QA** | `validateMdeStrict` + `inspect-dom.mjs` + `audit-mp4.mjs` | MotionForge (`contact_sheet.py`, `textcheck.mjs`), ft-motion (`sheet.png`), Motion Lab (`scdet`/`ebur128`) | Ajouter `scripts/contact-sheet.mjs` (0 dep Python), outil MCP `build_contact_sheet`, et alerte `TEXT_DENSITY_HIGH`. |
| **Pipeline de rendu** | Chrome CDP + FFmpeg (`xfade` + `sidechaincompress`) | Genmotion (Skia workers), Lumina (Rust GPU UI) | Ne pas réécrire le moteur en Skia ou Rust maintenant : préserver Tailwind v4, Shiki, Playwright et Three.js. |
| **Concurrence & HW** | Adaptatif (1 worker ≤4 threads / ≤9GB RAM, `BELOW_NORMAL`) | givemotion (`src/parts.js` 1–2s), ft-motion (subframes lourds) | Conserver la légèreté sur CPU 2C/4T ; ne pas imposer de motion blur multi-subframe par défaut. |
