# givemotion: `givemotion/givemotion`

1. **General presentation**: `https://github.com/givemotion/givemotion`, `616★`, licence `MIT`, language `JavaScript`, last push verified `2026-12-17`. Self-contained video generator with **zero npm dependencies**.
2. **Technical architecture**: Minimalist architecture oriented towards HTML blocks (`blocks/*.html`), incremental render by segments (`src/parts.js`), AI discovery file (`llms.txt`) and `check` + `snapshot` loop.
3. **Technologies used**: Pure JavaScript (0 npm dependencies), HTML, AI skills.
4. **Main innovations**: Concise `llms.txt` at the root, **incremental re-render of 1–2s per part** (`src/parts.js`), and ultra-fast `check` + `snapshot` verification loop.
5. **Features really implemented**:
   - `llms.txt` for agent discovery.
   - `src/parts.js` (incremental splitting).
   - 12 styles, 22 HTML blocks (`blocks/*.html`).
   - Skill `skills/givemotion/`.
6. **Strengths**: Radical simplicity, zero dependencies, instant start for an LLM thanks to `llms.txt`.
7. **Weaknesses**: Less rich in 3D, VS Code syntax highlighting (Shiki) or multi-layer orchestration than MDE.
8. **Limits and technical problems**: The pure HTML incremental render assumes strict isolation of the segments.
9. **Quality of the documentation**: Excellent for AI agents through `llms.txt`.
10. **Quality of the tests**: Oriented towards the `check` + `snapshot` loop.
11. **Quality of the integration with AI agents**: Reference of the sector for minimalist LLM onboarding (`llms.txt`).
12. **Features reusable in MDE**:
    - **Root `llms.txt` (< 50 lines)** also exposed as the MCP resource `motion://llms.txt`.
    - Fast visual feedback loop (completed by `scripts/contact-sheet.mjs`).
13. **Difficulty of integration in MDE**: **Very low**.
14. **Risks and incompatibilities**: None for `llms.txt`; MDE's SHA-256 cache per scene already covers part of the incremental render.
15. **Recommendations**: Adopt `llms.txt` and the MCP resource `motion://llms.txt` immediately (**ADR-002**).
