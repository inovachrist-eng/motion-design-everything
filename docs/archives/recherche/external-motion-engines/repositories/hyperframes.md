# HyperFrames: `heygen-com/hyperframes`

1. **General presentation**: `https://github.com/heygen-com/hyperframes`, `113,721★`, licence `Apache-2.0`, language `TypeScript`, last push verified `2026-12-25`. Reference HTML → video platform driven by GSAP and AI agents.
2. **Technical architecture**: Paused GSAP timelines (`window.__timelines`), modular skills (`skills/hyperframes/references/`), `skills-manifest.json`, `registry/`, and `themes/`.
3. **Technologies used**: TypeScript, HTML/CSS, GSAP, JSON skills manifest.
4. **Main innovations**: **Progressive skill architecture** (light `SKILL.md` + specialised `references/` + `skills-manifest.json`), and deterministic control of paused GSAP timelines.
5. **Features really implemented**:
   - `window.__timelines` (paused GSAP).
   - `skills/hyperframes/references/`.
   - `skills-manifest.json`, `registry/`, `themes/`.
6. **Strengths**: Massive adoption, exemplary organisation of the skills so as not to saturate the LLM context, deterministic render model very close to MDE (`window.seekTo(t)`).
7. **Weaknesses**: Oriented towards the HeyGen ecosystem for some media integrations.
8. **Limits and technical problems**: Less focused on blocking multi-act validation and on the 3-file DI architecture specific to MDE v5.
9. **Quality of the documentation**: Exceptional (references split by subject).
10. **Quality of the tests**: Mature and widely proven ecosystem.
11. **Quality of the integration with AI agents**: Absolute reference of the market for the progressive discovery of skills.
12. **Features reusable in MDE**:
    - Pattern **`skills/mde/SKILL.md` + `references/` + sub-skills** (**ADR-002**).
    - Conceptual compatibility with the `window.seekTo(t)` contract already used in MDE.
13. **Difficulty of integration in MDE**: **Very low** (100% aligned with `skills/registry.json` and `apps/mcp-server/src/skills-loader.ts`).
14. **Risks and incompatibilities**: None; do not duplicate the HyperFrames runtime in MDE.
15. **Recommendations**: Adopt the **modular skill pattern** in full for `skills/mde/` (**ADR-002**).
