# Motion Anything: `nexu-io/motion-anything`

> **Verified URL correction**: `anthropics/motion-anything` returns **HTTP 404**. The real verified repository is `https://github.com/nexu-io/motion-anything`.

1. **General presentation**: `https://github.com/nexu-io/motion-anything`, `1220★`, licence `Apache-2.0`, last push verified `2026-12-23`. Multi-agent conversational motion design platform.
2. **Technical architecture**: Library of movement recipes, brand packs (`DESIGN.md`), 8 coding agent engines + BYOK, and multi-target export.
3. **Technologies used**: JSON, CSS, React, Lottie, MP4, GIF, multi-agent connectors.
4. **Main innovations**: **59 `DESIGN.md` brand packs**, **403 movement recipes**, **4 triggers**, **13 movement verbs**, export to 6 formats.
5. **Features really implemented**:
   - 59 `DESIGN.md`, 403 recipes, taxonomy of 4 triggers / 13 verbs.
   - Support for 8 coding agent engines + BYOK.
   - JSON/CSS/React/Lottie/MP4/GIF exports.
6. **Strengths**: Very clear semantic vocabulary of movement (verbs + triggers), easy for an LLM to drive.
7. **Weaknesses**: Oriented towards snippets/single animations rather than narrative documentaries synchronised to the voice over several minutes.
8. **Limits and technical problems**: No complete audio-first pipeline with `xfade` without A/V drift.
9. **Quality of the documentation**: Strong thanks to the 59 structured `DESIGN.md` packs.
10. **Quality of the tests**: Not audited in depth in this pass (API data/metadata verified).
11. **Quality of the integration with AI agents**: Excellent (natively multi-agent).
12. **Features reusable in MDE**:
    - Vocabulary of **movement verbs and triggers** in `skills/mde/animation/SKILL.md`.
    - Modular structure of token packs (`tokens.mde.json` already in place in MDE).
13. **Difficulty of integration in MDE**: **Low** for the taxonomy in the skills; **Medium** for a dedicated recipe gallery.
14. **Risks and incompatibilities**: Do not copy 403 recipes wholesale without deterministic validation in the MDE engine.
15. **Recommendations**: Take inspiration from the compact vocabulary (movement verbs) to enrich the documentation of the MDE skills.
