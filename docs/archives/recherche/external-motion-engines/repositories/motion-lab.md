# Motion Lab: `berlinify/motion-lab`

1. **General presentation**: `https://github.com/berlinify/motion-lab`, `64★`, **no licence declared (`no license`)**, language `TypeScript`, last push verified `2026-10-25`.
2. **Technical architecture**: **3 pipelines** coexist (Remotion + Motion Canvas + Satori/resvg), accompanied by Claude Code skills that use FFmpeg (`scdet`, `silencedetect`, `ebur128`).
3. **Technologies used**: TypeScript, Remotion, Motion Canvas, Satori/resvg, FFmpeg, Claude Code Skills.
4. **Main innovations**: Automated post-render audit directly through standard FFmpeg filters (`scdet` for the cuts, `silencedetect` for the gaps, `ebur128` for the loudness).
5. **Features really implemented**:
   - 3 pipelines (Remotion, Motion Canvas, Satori/resvg).
   - FFmpeg audit skills (`scdet`, `silencedetect`, `ebur128`).
6. **Strengths**: Objective QA that can be automated through FFmpeg without a heavy dependency.
7. **Weaknesses**: **No open-source licence** → no copying of code allowed.
8. **Limits and technical problems**: Maintaining 3 pipelines is too heavy for a unified engine.
9. **Quality of the documentation**: Decent, through the Claude Code skills.
10. **Quality of the tests**: Pragmatic FFmpeg audits.
11. **Quality of the integration with AI agents**: Good Claude Code integration.
12. **Features reusable in MDE**: **Only the architectural idea** (no code copied) of strengthening `scripts/audit-mp4.mjs` with `scdet` / `silencedetect` / `ebur128` in a later phase.
13. **Difficulty of integration in MDE**: **Low** (clean reimplementation through FFmpeg, already present).
14. **Risks and incompatibilities**: **Legal risk** if code were copied (`no license`).
15. **Recommendations**: Never import code from this repository; document the FFmpeg audit as a good practice in `skills/mde/quality-control/SKILL.md`.
