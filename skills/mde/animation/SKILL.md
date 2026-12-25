---
name: mde-animation
description: Motion physics and deterministic timing for MDE v5 — solveSpring, mixOklabHex, seededNoise, GSAP seekTo(t), and progressive cues.
version: 1.0.0
---

# MDE Animation

- **Horloge pure `f(t)`** : toute animation doit être calculable à un instant exact via `window.seekTo(t)` — aucune dépendance à la frame précédente.
- **Primitives déterministes** (`packages/artistique/src/physics.ts`) :
  - `solveSpring(t, config)` pour des entrées organiques sans overshoot incontrôlé.
  - `mixOklabHex(a, b, t)` pour des transitions de couleur perceptuelles propres.
  - `seededNoise(seed, x)` pour les micro-mouvements et tremblements reproductibles.
- **Verbes de mouvement câblés dans `compiler.ts`** (`scene.motionVerb` / `MOTION_VERBS`) : `reveal`, `spring-pop`, `drift`, `focus`, `snap`, `trace`, `orbit`, `counter`, `glide`, `hold`.
- **Flou de mouvement léger (`motionBlur`)** : `off` (défaut) | `directional` (filtre SVG `feGaussianBlur` piloté par la vitesse instantanée, coût `0%` à l'arrêt) | `ghosting` (3 échos sur flux SVG & `spatial-3d`) | `shader` (3 taps directionnels dans WebGL1 `backgrounds.ts`) | `auto`.
- **Cues progressives** : toute scène de plus de `6s` doit exposer au moins 2 `cues[]` alignées sur la narration.
