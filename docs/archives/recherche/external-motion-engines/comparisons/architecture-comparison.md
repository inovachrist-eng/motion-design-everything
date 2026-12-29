# Architectural comparison

| Axis | MDE v5 | Notable external models | Lesson retained for MDE |
|---|---|---|---|
| **Representation** | 3-file DI (`vision` + `tokens` + `storyboard`) + `SceneGraph` | Genmotion (`Creative IR`), HyperFrames (DOM+GSAP) | Keep `.mde.json` compatibility and enrich the primitives incrementally (`physics.ts`, `validate.ts`): **ADR-001**. |
| **AI discovery** | `skills/registry.json` + MCP | givemotion (`llms.txt`), HyperFrames (`references/`) | Add a root `llms.txt` (< 50 lines) + resource `motion://llms.txt` + modular hub `skills/mde/`: **ADR-002**. |
| **QA loop** | `validateMdeStrict` + `inspect-dom.mjs` + `audit-mp4.mjs` | MotionForge (`contact_sheet.py`, `textcheck.mjs`), ft-motion (`sheet.png`), Motion Lab (`scdet`/`ebur128`) | Add `scripts/contact-sheet.mjs` (0 Python deps), MCP tool `build_contact_sheet`, and alert `TEXT_DENSITY_HIGH`. |
| **Render pipeline** | Chrome CDP + FFmpeg (`xfade` + `sidechaincompress`) | Genmotion (Skia workers), Lumina (Rust GPU UI) | Do not rewrite the engine in Skia or Rust now: preserve Tailwind v4, Shiki, Playwright and Three.js. |
| **Concurrency & HW** | Adaptive (1 worker ≤4 threads / ≤9GB RAM, `BELOW_NORMAL`) | givemotion (`src/parts.js` 1–2s), ft-motion (heavy subframes) | Keep it light on a 2C/4T CPU; do not impose multi-subframe motion blur by default. |
