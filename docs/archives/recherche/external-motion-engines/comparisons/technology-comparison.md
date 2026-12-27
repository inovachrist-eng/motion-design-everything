# Comparaison technologique

| Technologie / Stack | Présent dans | Forces | Limites pour MDE | Décision |
|---|---|---|---|---|
| **TypeScript + Node 24 + Chrome CDP + FFmpeg** | MDE v5 | Zéro build lourd, support complet Tailwind v4, Shiki, SVG, WebGL, Playwright, `xfade` | Coût mémoire Chrome si trop de workers parallèles | **Conserver** (base actuelle adaptative). |
| **Skia natif (workers)** | Genmotion | Rendu vectoriel rapide haute qualité (CRF 14) | Dépendance native, perte de l'écosystème HTML/CSS/Shiki/Three.js | **Rejeter** pour le cœur du moteur. |
| **Rust GPU (`bytemuck` zero-copy)** | Lumina | 50K formes @ 120Hz, sûreté mémoire | Compositeur UI, pas un moteur vidéo déclaratif | **Rejeter** comme remplacement. |
| **GSAP (timelines en pause)** | HyperFrames, MDE | Rendu déterministe exact frame par frame | — | **Conserver** (`window.seekTo(t)`). |
| **Primitives mathématiques pures TS** (`solveSpring`, `mixOklabHex`, `seededNoise`) | Genmotion, ft-motion | 0 dépendance, 100 % déterministes, testables en Vitest | — | **Adopter** (`packages/artistique/src/physics.ts`). |
| **FFmpeg `tile` / `scale` contact sheet** | MotionForge, ft-motion (idée) | 0 dépendance Python, instantané sur Windows/Linux | — | **Adopter** (`scripts/contact-sheet.mjs`). |
| **`llms.txt` + Skills modulaires** | givemotion, HyperFrames | Coût tokens minimal, routage progressif pour LLM | — | **Adopter** (`llms.txt` + `skills/mde/`). |
