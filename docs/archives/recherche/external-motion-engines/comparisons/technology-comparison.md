# Technology comparison

| Technology / Stack | Present in | Strengths | Limits for MDE | Decision |
|---|---|---|---|---|
| **TypeScript + Node 24 + Chrome CDP + FFmpeg** | MDE v5 | Zero heavy build, complete support for Tailwind v4, Shiki, SVG, WebGL, Playwright, `xfade` | Chrome memory cost if too many parallel workers | **Keep** (current adaptive base). |
| **Native Skia (workers)** | Genmotion | Fast high-quality vector render (CRF 14) | Native dependency, loss of the HTML/CSS/Shiki/Three.js ecosystem | **Reject** for the core of the engine. |
| **Rust GPU (`bytemuck` zero-copy)** | Lumina | 50K shapes @ 120Hz, memory safety | UI compositor, not a declarative video engine | **Reject** as a replacement. |
| **GSAP (paused timelines)** | HyperFrames, MDE | Exact deterministic render frame by frame | — | **Keep** (`window.seekTo(t)`). |
| **Pure TS mathematical primitives** (`solveSpring`, `mixOklabHex`, `seededNoise`) | Genmotion, ft-motion | 0 dependencies, 100% deterministic, testable in Vitest | — | **Adopt** (`packages/artistique/src/physics.ts`). |
| **FFmpeg `tile` / `scale` contact sheet** | MotionForge, ft-motion (idea) | 0 Python dependencies, instantaneous on Windows/Linux | — | **Adopt** (`scripts/contact-sheet.mjs`). |
| **`llms.txt` + modular Skills** | givemotion, HyperFrames | Minimal token cost, progressive routing for LLMs | — | **Adopt** (`llms.txt` + `skills/mde/`). |
