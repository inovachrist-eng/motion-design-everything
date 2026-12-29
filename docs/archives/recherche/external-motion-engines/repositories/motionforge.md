# MotionForge: `aykutucesai/motionforge`

1. **General presentation**: `https://github.com/aykutucesai/motionforge`, `329★`, licence `MIT`, main language `HTML`, last push verified `2026-11-03`. Multi-engine toolbox oriented towards visual styles and automated QA.
2. **Technical architecture**: Three engines coexist (`canvas/`, `hyperframes/`, `remotion/`), completed by Python/Node utilities for inspection, editing and mixing.
3. **Technologies used**: HTML, Canvas 2D, HyperFrames, Remotion, Three.js (3D), Node.js (`mjs`), Python (`py`), Shell (`sh`).
4. **Main innovations**: Catalogue of **100 styles spread over 20 categories** and pragmatic pre/post-render quality control tooling (contact sheet, text density, safe area, loudness).
5. **Features really implemented**:
   - 3 engines (`canvas/`, `hyperframes/`, `remotion/`) + Three.js.
   - Verified tools: `avatar/`, `contact_sheet.py`, `cover_safe_area.py`, `cutout.py`, `export.mjs`, `loudness.sh`, `mouth_curve.py`, `readcheck.mjs`, `review.mjs`, `textcheck.mjs`, `word_timings.py`.
6. **Strengths**: Very concrete visual/text QA (`contact_sheet.py`, `textcheck.mjs`, `readcheck.mjs`), broad stylistic coverage, permissive `MIT` licence.
7. **Weaknesses**: Multiplication of 3 parallel render engines, which increases the maintenance surface.
8. **Limits and technical problems**: Unification of the intermediate representation less strict than a real single Creative IR.
9. **Quality of the documentation**: Decent, through the directory structure and the explicitly named tools.
10. **Quality of the tests**: Oriented towards check scripts (`review.mjs`, `textcheck.mjs`, `readcheck.mjs`) rather than a unified type contract.
11. **Quality of the integration with AI agents**: Good for pre-delivery inspection workflows thanks to the contact sheets and reading checks.
12. **Features reusable in MDE**:
    - **Contact sheet** (`contact_sheet` in Node/FFmpeg without a Python dependency).
    - **Text density check** (`TEXT_DENSITY_HIGH` in words/second in `validate.ts`).
13. **Difficulty of integration in MDE**: **Low** (implemented in P0/P1 through `scripts/contact-sheet.mjs` and `validate.ts`).
14. **Risks and incompatibilities**: Do not introduce mandatory Python nor duplicate 3 render engines.
15. **Recommendations**: Adopt the concept of the **contact sheet** and the **text density** guardrail; keep a single declarative MDE pipeline.
