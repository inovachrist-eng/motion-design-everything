# Lot 1: Report

Date: 2026-12-26. Branch: `mde-v8/lot-1`. **The five criteria are met. The pilot's narration is aligned and accepted on listening. Lot closed.**

| Criterion | Result |
|---|---|
| v6 refused by at least 4 rules | 8 distinct blocking rules |
| v5 not refused on its proportions | Yes: simple warning (editorial 59.7% for a maximum of 45%) |
| One invalid example per error code | Yes; a test compares the list of examples with the list of codes |
| 60 min compiled in less than 2 s | 61.3 min in 0.28 s, with estimated text widths |
| No drift over 60 min | Yes, integer computation at 24, 25, 30 and 60 frames/s |

Tests: 216 TypeScript passed, including 82 new ones; `docs:check` without errors. Rust not run again: no Rust file changed.

## Delivered

- `packages/mde-core`: strict format, integer clock, alignment to the text, resolution of positions, of the camera and of *magic moves*, contracts, linter, diagnostics.
- `scripts/mde8.mjs`: `check` (v8 project, or old film with `--legacy`) and `migrate` (writes a new folder, never touches the source).

## Results on the real films

| | v5 | v6 |
|---|---|---|
| Editorial | 59.7% | 0% |
| Real media | 21.6% | 0% |
| Characters | 16.3% | 0% |
| 3D | 2.4% | 100% |
| Scenes with data carried over | 16 / 52 | 0 / 15 (texts listed in the conversion report) |

- **v5 is refused too**, for other reasons: 40 scenes frozen for more than 3 s, a 3D shot that is too long and without a role, a composition repeated three times. The old format does not describe all the inner animations of a layout: the number of frozen scenes is therefore a maximum.
- The areas of the old layouts are estimates. In v6, the 3D scene fills the whole frame and therefore counts as the dominant element.

## Alignment of the pilot

- Tool: `faster-whisper` 1.2.1, `small` model (MIT licence), local, in `D:/CODAGE/mde-tools`. Script: `scripts/align-narration.py`.
- 221 words for 90 s, computed in 33 s on this PC with 2 threads.
- Second pass, split and set differently, with the same model: median difference 0.02 s, 0.094 s at most for 95% of the 204 words in common. This is a measurement of stability, not a proof of accuracy.
- 7 misheard words corrected, 1 start moved, 9 invented words deleted (a false subtitle credit over archive sounds). The corrections are deduced from the context and written in `pilot-90s.corrections.json`.
- 13 words stay below 0.6 confidence, including "7 260". They are marked `reviewed`: the user accepted the control video as a whole ("potable", passable), without going into detail word by word.
- "207": the real attack is between 22.1 and 22.3 s, the tool gives 22.36 s.
- After 78 s, it is no longer the narrator that is heard but archives: "Sony" is not very sure.

## Limits

- **No picture is produced**: the v8 render begins in lot 2.
- The 60 min rule is tested on a synthetic narration; the real text was compiled only on 25 s.
- Inner positions of the charts simplified; text widths estimated.
- Hiding of the subject not checked (planned for lot 3).
- Any character is refused as long as no validated Rive file exists.

## To watch in lot 2

The precise timing of "207 %" and "7 260": to be reviewed on the first pictures.
