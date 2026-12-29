# Summary of December 2026: critiques, reference, external audit

Four opinions on the same question ("why is the showreel made by the software less good than it should be?"): 31 usage critiques, the person's opinion, a reference video made with the same model, and the plan of an external audit. This document says what was kept, changed or refused, and why.

## The finding

The engine was not at fault: the same model, in the same browser, can do better. What was missing was **material ready for pure movement**: the atelier knew how to tell a story and show figures, not how to make a word act. So the AI started from nothing, with letters made of strokes and facets, for lack of a font and smooth volume at hand.

## The external audit, point by point

| Proposal | Decision | Reason |
| --- | --- | --- |
| Frames as a pure function of time, seeded randomness | **Kept** | Already the engine's rule: no `Math.random` in the components. `aleatoire(graine)` (Mulberry32) avoids going back to it |
| Five reference behaviours | **Kept, plus one** | `mot-qui-agit` (seven gestures), `trame-vivante`, `nuee-en-mot`, `ruban-tisse`, `tunnel-de-formes` with its burst of colours, `finition` |
| `@mde/behaviors` package with a Zod contract | **Adapted** | The atelier already does this work: entry, checked settings, search, copy into the project, opinion after use. A second catalogue would have divided the memory. `reglages.json` is the contract, the test `scene-use.test.ts` checks it |
| `renderFrame({ frame, seed… })` | **Adapted** | Each component exposes its drawing function (`dessinerMot`, `dessinerRuban`…) in addition to the layer: it can be reused in a drawing of your own |
| Permanent HUD layer (timer, chapter, bar) | **Adapted** | `finition`: edges, grain, bands and a readable marker. No timer and no bar: in the reference, they are unreadable and say nothing |
| Compact index of the behaviours | **Already there** | `atelier_search` returns a few lines per item |
| Method loaded in pieces | **Already there, strengthened** | The essentials at the start, the method in one request, two new pages (`showreel`, `film-json`) |
| `SKILL.md` at 400 machine-like words, four blocks everywhere | **Refused** | Would have deleted proven knowledge for an arbitrary limit |
| Reduce the MCP to 5 or 7 tools | **Refused** | The person's lasting rule: enrich, never reduce. Each tool now says its family first, which solves the real problem (choosing) |
| Rhythm analysis in Rust (Symphonia, RustFFT, NAPI) | **Adapted** | `analyze_rhythm`: FFmpeg, already supplied, and a hundred lines. Finds 128.00 on the showreel's music in 0.2 s, without compiling anything |
| Volume at −14 LUFS and music that steps back under the voice | **Already there** | Documented in `film-json.md`; `soundtrack` keeps a piece of music intact |
| Measurement of the 15 s showreel | **Kept** | Below |

## What the reference teaches

A real, enormous typeface, a word that acts out its meaning, real blur, smooth volume, a scene born from the one before. What we do not take from it: the absence of sound, the tiny markers, the empty pictures, the data without a purpose. The lesson is in the atelier: `le-mot-est-l-acteur`.

## The 31 critiques

| No. | What changed |
| --- | --- |
| 1 | The connection command first removes the old one |
| 2 | The program notices that its folder has changed and the portal offers to redo the connection |
| 3 | A sentence under the command: if it is not found, paste it into a conversation |
| 4 | Each startup step writes its duration in the journal |
| 5 | `workspace` says the version, the folder, the address, and warns if two copies are getting mixed up |
| 6, 7 | `project_create` answers in ten lines; what needs the repository is no longer sent |
| 8 | Page `mde/film-json` |
| 9 | Families of tools |
| 10 | Page `mde/showreel` |
| 11 | Six components, four drawing tools, one lesson |
| 12, 13 | The search no longer confuses "reel" and "réelle" (real), ignores durations, and says "nothing close" |
| 14 | A finished render names the items to rate |
| 15 | One embedded variable font, with Inter and EB Garamond. **Others remain to be chosen** |
| 16 | The preview no longer looks for an encoder and no longer rereads the music |
| 17, 18 | Scene and second on each picture; `around` returns twelve consecutive frames |
| 19 | Said in the description of `project_render` |
| 20 | `project_share` |
| 21, 22, 23 | `music` and `soundbeds` explained, `soundtrack` for a piece of music kept as is |
| 24 | `impulsion-128`, with the map of its beats |
| 25 | `direction.bpm`; the components receive `film` and `temps` |
| 26 | `trame-vivante` accepts a real photo. The wall has disappeared from the showreel |
| 27, 28, 29 | Scenes replaced |
| 30 | The name and the trade are settings of the last scene |
| 31 | Embedded fonts. **The music has still not been listened to by a person** |

## Measurements

On 28 December 2026, on a PC with 4 cores, 8 GB and an Intel HD 620 card.

| Measurement | Before | After |
| --- | --- | --- |
| Eight preview pictures | 67 s, then 8 to 18 s in the same place | 9 s, each with its name |
| First answer of `project_create`, without the atelier | 11,099 characters | 2,481 |
| Same second, same picture | not measured | 10 frames out of 10 identical to the pixel, drawn in order then out of order |
| 15 s showreel, 1080p at 60 frames per second | v01: less than 3 min | v02: 6 min 10 s |
| Volume, peak | −14.2 LUFS, −2.9 dBFS | −14.1 LUFS, −3.0 dBFS |
| The same as a draft (`draft`, 24 frames per second) | not measured | 2 min 20 s, 0.9 GB of memory at the peak |
| Copy to send | none | 9.95 MB, made in less than two minutes |

The first slow preview came mostly from a busy computer: once calm, the old engine took 8 to 18 s. The gain comes from the names on the pictures, not from speed.

The render takes twice as long, because of the real blur: each frame is drawn 4 to 12 times. The grains and the ribbon cost the most. Lowering `obturateur` to 0 makes the first draft much faster.

Not measured: the memory of the render in final quality, and two renders run in parallel.
