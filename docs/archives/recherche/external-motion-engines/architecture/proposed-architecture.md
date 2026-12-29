# Proposed target architecture: MDE v5.1 (incremental)

The architecture keeps the existing separation into 9 layers in full and adds three targeted pillars without breaking any API:

1. **Progressive AI discovery (`llms.txt` + `skills/mde/`)**
   - `llms.txt` at the root (< 50 lines) + MCP resource `motion://llms.txt`.
   - `skills/mde/SKILL.md` (light hub) → `references/{architecture,schema-reference,layouts-and-mcp,rendering-and-qa}.md` + 5 specialised sub-skills (`composition`, `animation`, `vector-design`, `storytelling`, `quality-control`).
   - The 14 existing skills in `skills/registry.json` are **preserved** without regression.
2. **Mathematical & perceptual primitives (`packages/artistique/src/physics.ts`)**
   - `solveSpring` (analytical damped spring, 100% deterministic).
   - `mixOklabHex` (perceptual OKLab colour interpolation that avoids grey mud between complementary hues).
   - `seededNoise` (pseudo-random noise, a pure function of `(seed, x)`).
3. **Fast QA loop (`contact-sheet.mjs` + `TEXT_DENSITY_HIGH` + audio auto-align)**
   - `scripts/contact-sheet.mjs` assembles the preview PNGs into a contact sheet with FFmpeg (0 Python dependencies).
   - MCP tool `build_contact_sheet` exposing the generation directly to the agents.
   - Non-blocking alert `TEXT_DENSITY_HIGH` (`> 4.5 words/s`) in `validateMdeStrict`.
   - Automatic alignment of the end of the audio on the video duration in the final non-beat concat branch of `scripts/render-artistique.mjs`.
