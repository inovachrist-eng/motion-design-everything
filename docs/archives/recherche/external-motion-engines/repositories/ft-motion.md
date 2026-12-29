# ft-motion: `imserhatdemir/ft-motion`

1. **General presentation**: `https://github.com/imserhatdemir/ft-motion`, `49★`, licence `MIT`, language `JavaScript`, last push verified `2026-10-30`. Pure Canvas 2D engine focused on deterministic render and synthesised sound.
2. **Technical architecture**: **Canvas 2D render as a pure function of time** `f(t)`, multi-subframe supersampling for motion blur, contact sheet `sheet.png`, audio synthesis `-14 LUFS` (numpy/scipy), structured brief `prompts/VIDEO_BRIEF.md`.
3. **Technologies used**: JavaScript, Canvas 2D, FFmpeg, Python (`numpy`/`scipy`).
4. **Main innovations**: Strict temporal purity (no state dependent on the previous frame), multi-subframe motion blur, and `-14 LUFS` audio normalisation.
5. **Features really implemented**:
   - Canvas 2D `f(t)`.
   - Multi-subframe motion blur.
   - `sheet.png` (contact sheet).
   - Sound synthesis `-14 LUFS`.
   - `prompts/VIDEO_BRIEF.md`.
6. **Strengths**: Zero temporal drift, smooth look thanks to motion blur, excellent audio discipline.
7. **Weaknesses**: High CPU cost of the multi-subframe (poorly suited as a default on a 2C/4T CPU such as i5-7300U).
8. **Limits and technical problems**: Less suited to editorial compositions rich in HTML/Tailwind/Shiki.
9. **Quality of the documentation**: Good, through `prompts/VIDEO_BRIEF.md`.
10. **Quality of the tests**: Centred on visual inspection with `sheet.png`.
11. **Quality of the integration with AI agents**: Very clear thanks to the structured brief and the contact sheet.
12. **Features reusable in MDE**:
    - **Contact sheet** (`scripts/contact-sheet.mjs`).
    - Discipline of the **pure function of time** (`window.seekTo(t)` + `seededNoise` in `physics.ts`).
13. **Difficulty of integration in MDE**: **Low** (contact sheet and seeded noise integrated).
14. **Risks and incompatibilities**: The multi-subframe motion blur must stay **optional** to preserve speed on modest hardware.
15. **Recommendations**: Adopt the principle of the **contact sheet** and strengthen temporal determinism (`seededNoise`).
