# Features to adopt (P0 / P1)

Each feature retained solves a real need of MDE with low complexity and zero new heavy dependency.

| Priority | Feature | Inspiration | MDE implementation | Impact |
|---|---|---|---|---|
| **P0** | **Root `llms.txt` (< 50 lines)** + MCP resource `motion://llms.txt` | `givemotion` | `llms.txt` + `apps/mcp-server/src/index.ts` | Instant discovery of the engine by any AI agent. |
| **P0** | **Modular skill ecosystem `skills/mde/`** | `hyperframes`, `MotionCraft` | `skills/mde/SKILL.md` + `references/` + 5 sub-skills (`composition`, `animation`, `vector-design`, `storytelling`, `quality-control`) | Progressive routing without saturating the LLM context. |
| **P0** | **Contact sheet (`contact-sheet`)** | `motionforge`, `ft-motion` | `scripts/contact-sheet.mjs` + MCP tool `build_contact_sheet` | Visual inspection in a single picture before a 1080p render. |
| **P0** | **Automatic alignment of the end of the audio (`apad` + `-t`)** | Internal MDE audit (`v5`/`v6`) | `scripts/render-artistique.mjs` (final non-beat concat branch) | Eliminates the residual audio/video drift on long exports. |
| **P1** | **Physical & perceptual primitives** | `genmotion`, `ft-motion` | `packages/artistique/src/physics.ts` (`solveSpring`, `mixOklabHex`, `seededNoise`) | Perceptual colour transitions (OKLab), exact springs, 100% deterministic noise. |
| **P1** | **Alert `TEXT_DENSITY_HIGH` (> 4.5 words/s)** | `motionforge` (`textcheck.mjs`) | `packages/artistique/src/validate.ts` (non-blocking warning) | Protects readability and rhythm without blocking the special editorial cases. |
