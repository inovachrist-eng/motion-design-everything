# Innovation opportunities (Medium / long-term horizon)

1. **Enriched automatic FFmpeg audit** (conceptually inspired by `motion-lab`, cleanly reimplemented): integrate `scdet` (shot detection), `silencedetect` (audio gaps) and `ebur128` (loudness `-14` / `-16 LUFS`) directly into `scripts/audit-mp4.mjs`.
2. **Incremental differential render at sub-scene level** (inspired by `givemotion/src/parts.js`): complete the existing SHA-256 cache per scene with a preview per chapter in < 5 s.
3. **Library of typed movement verbs** (inspired by `motion-anything`): connect 10–15 declarative verbs (`reveal`, `drift`, `focus`, `counter`, `trace`, `orbit`…) directly to the `solveSpring` and `mixOklabHex` curves.
4. **Optional motion blur mode** (dedicated `cinema` profile): can be enabled only on multi-core machines for 3D scenes or fast transitions.
5. **Self-critique loop on the contact sheet**: a dedicated QA agent inspects `contact-sheet.png`, reports the overloaded or unreadable scenes, patches through `patch_mde_scene` and reruns only `--only-scenes`.
