# Lot 0: Report

Date: 2026-12-26. Branch: `mde-v8/lot-0`. **One acceptance criterion out of three is not met.**

| Criterion | Result |
|---|---|
| Difference between runs ≤ 15% | **Not met** in 2D, except in series 3; 3D out of bounds in series 3 |
| Tests green | Yes: 134 TypeScript, 2 Rust (`ms-mde-core`), `docs:check` |
| Badge covered by a picture test | In part: position and size measured in a real Chrome, without pixel comparison |

## Fixes

| Audit | Change | Proof |
|---|---|---|
| V5-01 | The original position of an element is read before any animation | Old code: 362 px of offset; new: ≤ 1 px |
| REN-03 | A failure of FFmpeg assembly or mixing stops the render, without a partial file | Failure and success tests of the common assembly function |
| REN-01 | Cache cleaned after the render; scenes of the current film never deleted | 1 MB ceiling: 2 scenes out of 2 reused on the second run |
| REN-04 | The `vbatch-*` batches are finally cleaned | Dedicated test |
| New | Chrome launched in private mode | First request: 3.9 s → 1.0 s in median (5 trials) |

The first complete render with the default cache will delete the old files above the ceiling. They can be regenerated if their sources still exist.

## Measurements

i5-7300U, 7.9 GB, `preview` profile. Five series of 3 runs, all kept in `docs/audit-v8/evidence/bench-lot0-serie*.json`.

| Series | 2D difference | 3D difference | Particularity |
|---|---|---|---|
| 1 | 49.7% | 9.7% | Busy machine |
| 2 | 26.2% | 14.2% | Waiting for a calm machine |
| 3 | 14.5% | 38.3% | Timing per phase |
| 4 | 55.1% | 10.5% | Chrome in private mode |
| 5 | 16.9% | 8.7% | Personal browser closed, 3.4 GB free |

- **Series 4, capture phase alone**: difference ≤ 10.4% on the four films. This figure was not used to judge the criterion. In series 5, it rises to 20.1%: judging on the capture alone would therefore not be enough either.
- **Unexplained anomaly**: in series 4, 8 to 13 s are lost outside the measured phases, on one short 2D film and the three long 3D films. Not reproduced in 4 targeted trials nor in series 5, with and without memory recording. Proxy, fonts and memory recording tested without a decisive effect.
- Cost per frame, depending on the series: 0.076 to 0.099 s in 2D, 0.095 to 0.158 s in 3D.
- Maximum memory: 0.9 GB. Audio / video offset: 0 frames. 10 s films only; nothing is proven for a long format.

## Findings to deal with later

- **The render is not reproducible to the pixel**: two identical renders differ (60 to 64 dB of PSNR, invisible), even with `libx264`. Lot 2 requires an identical picture: a reproducible capture or a written tolerance will be needed.
- The encoder of the `draft` profile changes with the load (`libx264` or `h264_qsv`), because its detection times out after 3 s.
- Without a master audio track, `durationSec` is ignored: example 01 (6 + 4 s) produces 7.66 s.
- The loop that waits for `seekTo` gives up after 50 tries without an error.

## Visual references

30 pictures of v5 and v6 at the same moments, sheets and storyboards in `entrainement/3/references-v8/`. This folder is ignored by Git: it exists only on this disk.
