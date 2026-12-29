# MotionCraft: `ahmdd4vd/MotionCraft`

1. **General presentation**: `https://github.com/ahmdd4vd/MotionCraft`, `36★`, licence `MIT`, language `JavaScript`, last push verified `2026-09-26`. Pure AI agent skill for Remotion, oriented towards art direction and audio/pixel QA.
2. **Technical architecture**: Skill-centred architecture (`skills/motioncraft/`) without reinventing a proprietary engine. Relies on 5 token-driven styles.
3. **Technologies used**: JavaScript, Remotion, Agent Skills.
4. **Main innovations**: **5 tokenised styles** (`pi-v2`, `pi-v2-dark`, `warm-paper`, `mono-editorial`, `tech-neon-soft`) and QA combining **pixel + audio synchronised to the word**.
5. **Features really implemented**:
   - `skills/motioncraft/`.
   - 5 token-driven presets.
   - Word-timed voice/music/pixel-audio QA.
6. **Strengths**: Shows that an **excellent structured skill** improves the final quality more than an extra layer of code.
7. **Weaknesses**: Coupled to Remotion.
8. **Limits and technical problems**: Smaller tooling surface than MDE's complete MCP server.
9. **Quality of the documentation**: Written directly for consumption by an LLM.
10. **Quality of the tests**: Centred on pixel/audio QA.
11. **Quality of the integration with AI agents**: Very strong (designed as a native skill).
12. **Features reusable in MDE**:
    - Philosophy of **token-driven presets** (`tokens.mde.json`).
    - Clear organisation of the thematic skills (`skills/mde/`).
13. **Difficulty of integration in MDE**: **Very low**.
14. **Risks and incompatibilities**: Do not copy the coupling to Remotion.
15. **Recommendations**: Take up the approach **high standards through tokens + pixel/audio QA** in `skills/mde/quality-control/SKILL.md`.
