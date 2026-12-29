# Lot 3: Report

Date: 2026-12-26. Branch: `mde-v8/lot-3`. Machine: i5-7300U, 7.9 GB.

| Criterion | Result |
|---|---|
| Forced stop then resume: nothing is recomputed | Yes. Process killed after 2 segments out of 3: only 1 was left to draw |
| Changing a scene recomputes only its segments | Yes. 1 segment out of 3 redrawn |
| 30 min: stable memory, sound at ≤ 1 frame | Yes. 43,373 frames in 1080p, 34 min 55 s. Average memory 1,061 MB then 1,078 MB, peak 1,226 MB. Sound / picture offset: 0.008 s |
| 10 defects injected, 10 detected | Yes, plus a forgotten object and a picture enlarged too much |

## Delivered

- **`packages/mde-render`**: 10 s segments named after their content, journal `*.render.jsonl`, resuming, cache cleaning, disk space check, four profiles (`draft`, `preview`, `production`, `final`).
- **`packages/mde-qa`**: 12 checks on the real picture, at the start, middle and end of each beat. Output: `qa.json` and contact sheet.
- Commands `mde8.mjs render --profile …` and `mde8.mjs qa`.

A piece damaged on the disk is spotted by its fingerprint and redrawn. The film is refused if a frame is missing, if a frame is shifted, or if the sound and the picture do not end together.

## What is taken from MDE

| Existing building block | Decision |
|---|---|
| Sound effects of `media-use` (Pixabay licence) | **Taken**: camera slide, figure that lands, element cited |
| Subtitles `subtitles.ts` | **Taken**, with a fix for a rounding that could write ",1000" |
| "Tokyo Washi" palette of `style-packs.ts` | **Already used** by the stage |
| `audit-mp4.mjs` | **Usable as is** on a v8 film |
| Wikimedia search, choice of styles, icons, timeline, cycle, comparison | **Lot 4**, when the subject needs them |
| Synthesised sounds of `sfx.ts` | Set aside: the real sounds are better |
| `contrast-guard.ts` | Set aside: it compares two colour codes, not text over a photo |
| 3D worlds, SVG actors | Set aside: rejected by the v8 brief |

## Speed

The 25 s pilot goes from 57.7 s to 13.9 s. In the `draft`, `preview` and `production` profiles:
- Chrome draws the page in a canvas and encodes it itself in H.264 on the graphics chip: no picture leaves the page;
- an unchanged page is not redrawn;
- without a compatible chip, the render goes back by itself to JPEG + x264. The `final` profile stays lossless (PNG + x264).

Against the lossless original: 49.6 dB for the chip, 48.8 dB for the old x264 setting. The draft and the preview came out at the wrong size: fixed (640 × 360 and 1280 × 720).

### The complete documentary (12 min 51 s, 1080p, Intel HD 620)

18,522 frames in 341 s, which is 2.3 times faster than playback, 193 beats, 117 scenes, 35% of real pictures, no error.

| Step | Time | Share |
| --- | --- | --- |
| Drawing and encoding in Chrome | 275.3 s | 81% |
| Assembly and sound | 25.4 s | 7% |
| Packaging of the segments | 14.0 s | 4% |
| Check of the segments | 10.1 s | 3% |
| Compilation, loading, list of sounds | 2.5 s | 1% |
| The rest, including the check of the frames | 13.9 s | 4% |

Additions requested by this film: ring, timeline, icons (Lucide, ISC), title area `top`, interludes, titles that take the largest possible size. A `wide` framing no longer zooms.

## Defects found and fixed during the lot

- The fingerprint of the pieces depended on the launch folder: everything would have been recomputed.
- The photo credit had too little contrast (4.4 for 4.5 required). A gradient makes it readable on any photo.
- A media file replaced without redoing its record went unnoticed: it is now an error (`MDE8_MEDIA_CHANGED`).

## Limits

- The checks spot defects, not a lack of taste. Human review remains mandatory.
- Between the three pictures checked per beat, a brief defect can escape.
- The 30 min test film repeats the pilot with different texts: it proves endurance, not quality.
- No music. The volume of the narration is not corrected (−18.4 LUFS).
- A single browser at a time: a second one was not tried.
