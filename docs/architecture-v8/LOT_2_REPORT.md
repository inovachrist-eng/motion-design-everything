# Lot 2: Report

Date: 2026-12-26. Branch: `mde-v8/lot-2`. **The three measurable criteria are met. The fourth, "better than v5", was approved by the user on 2026-12-26.**

| Criterion | Result |
|---|---|
| No cut in the sequence | 0 detected over 25 s, and camera checked frame by frame on a test sequence |
| Carried object at ≤ 1 px | Yes, measured in Chrome just before and on arrival |
| Continuous render = segmented render (≥ 50 dB) | 603 frames: 397 identical, minimum 73.9 dB |
| Sequence judged better than v5 | Yes, "it is already better" |

Render: 57.6 s for 603 frames in 1080p, which is 0.096 s per frame (a single run, a single profile, i5-7300U).

## The sequence

`entrainement/3/v8/` (ignored by Git, on this disk only): `project.mde8.json`, `paradoxe-v8.mp4`, `comparaison-v5-v8.mp4`.

1.3 million billion yen → €7,260bn → bar of Japan, then France → Japanese parliament → debt / GDP diagram = 207%.

- Real narration, 25.1 s, 9 beats, each entrance timed to a word.
- France: €3,460bn at the end of 2025 ([Insee](https://www.insee.fr/fr/statistiques/8955019)). Japan: figure from the narration, not cross-checked.
- Photo: Daderot, Wikimedia Commons, CC0, reframed to leave out shop signs. Content checked by an AI: human confirmation awaited.

## Delivered

- `packages/mde-stage`: stage (position, movement and drawing separated), *magic move*, tracking shot, clips frame by frame, real measurement of the texts, render and encoding.
- Kinds drawn: `number`, `text`, `quote`, `bar-chart`, `line-chart`, `flow`, `clip`, `photo`. Any other kind stops the render with a message.
- `mde8.mjs render`. It refuses a narration different from the one that was aligned, and a film that does not have the right number of frames.

## What the engine refused during this lot

- "207 %" quoted in a sentence where it is not said.
- A zoom in followed by a move back: two reversals in 10 s. The zoom was removed, the rule did not move.

Tests: 227 TypeScript passed, including 11 new ones; `docs:check` without errors.

## Limits

- `clip`, `quote` and `line-chart` are tested but not yet shown in a real passage.
- The camera speed goes back to zero between two movements; the carrying over of speed planned in § 2 of the specification is not done.
- The framing is checked on arrival, not over the whole trajectory. Contrast and hiding: lot 3.
- `rack` does not produce a focus effect yet.
- A single look, defined in `theme.ts`; `tokensRef` is not read yet.
- No sound effects and no music. Resuming after a stop will come in lot 3.
