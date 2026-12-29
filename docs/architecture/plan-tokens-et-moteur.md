# Fewer tokens, less waiting: plan and verification

Written on 28 December 2026, after two films of the benchmark (NEXORA and ABYSSE, empty atelier). Requested and approved by the person: P0, P1, P2.

## Where the time goes

| Minutes | NEXORA | ABYSSE |
| --- | --- | --- |
| The AI thinks and writes | 10.9 | 8.2 |
| Previews | 8.6 | 4.1 |
| Final renders | 2.6 | 4.2 (two) |
| Commands: sound, scripts, checks | 1.4 | 3.0 |
| Other tools | 1.3 | 0.5 |
| **Total** | **24.7** | **20.1** |

The 3D engine acts on the two large items. The AI no longer rewrites shaders, so it writes less. The drawing is done without a browser, so previews and renders wait less.

## The plan

`scene-hdr` is not a second engine: it is the project's 3D engine (`crates/ms-scene`), enlarged, with a start on a dark background.

| Lot | Work | Proof expected | Where it stands |
| --- | --- | --- | --- |
| P0 | Points, strokes and veils set in JSON; hand-written shape; real motion blur | NEXORA redone, compared blind | **Faster, but less beautiful: proof not obtained.** 74 s instead of 2.6 min, preview of 15 frames in 13 s. The person finds the original much more beautiful, and the full-size pictures confirm it: poor wireframe with broken-up strokes, thick and flat band of light, staircase edges, data strokes cut off sharply, background without air or depth. The two times are therefore not compared at equal quality. No blind comparison: the two can be told apart. Sources: `benchmark/analysis/nexora-scene-hdr/` |
| P0 | `atelier_use` returns the instructions | 0 source file read | **Done**: note, import line, functions. Not measured on a new film |
| P0 | Method: first picture early, grouped touch-ups, 10 rounds | number of rounds of a new film | **Written** in the method. Not measured |
| P1 | Sound check, light previews | fewer than 1,000 tokens per check | **Done**: `check_sound` answers in about 230 characters. Sheet and pictures reduced; their cost in tokens is not measured |
| P1 | Preview failed on a cold start, false "overloaded" message | 5 successful starts out of 5 | **Done**: 5 out of 5, plus 2 out of 2 with a brand new copy of the browser. The original failure was not reproduced: its cause remains probable, not proven |
| P2 | Light mode, all the tools stay available | size at the start | **Done**: `MDE_OUTILS=film` in the MCP's variables. 18 tools and 14,895 characters, instead of 82 and 47,977. `more_tools` brings back the others |
| P3 | Studio object in JSON: `profil`, `suit`, five materials | a beautiful object without a model or code | **Done**: example of about twenty lines in `scene-hdr.md`, drawn and reviewed |
| P3 | The atelier finds a piece by its technique | a search for "particules" finds what draws them | **Done**: read in the code, about 40 signs in `techniques.txt`. Tested, not yet measured on real projects |
| P3 | The atelier remembers the scenes set in `film.json` | a scene of the engine taken up in another film | **Not done**: it sees only code files. This is the next useful step, because a film made with the engine has little code |
| P2 | Film made in a light session | same film, two ways | **Not done**: needs a new film in another session |

## Rust or JavaScript

Measured on 28 December 2026 on the NEXORA film (450 frames, 74 s):

| Work | Who does it | Time |
| --- | --- | --- |
| Draw and encode the frames | Rust engine, graphics card, FFmpeg | 60 s |
| Assemble, mix the sound | FFmpeg | 7 s |
| Read the film, open the page, voice | Node and Chrome | 5 s |

The engine alone, without Node or Chrome, takes 63 s for the same scenes: the same. Rewriting the conductor in Rust would therefore gain only a few seconds. The time is in the drawing, and that is where it was won back.

The rule: **everything that computes is in Rust; Node passes things on.** Titles and React components need a page, so Chrome: they stay in TypeScript. The largest `.js` file of the repository (13,962 lines) comes from an outside extension, `impeccable`.

## Verifying

1. Each lot has its tests, run before moving on to the next.
2. The engine: same pictures as before on the scenes that exist, then the time per frame.
3. The two reference films remain those of the frozen program `c76963b`. The ABYSSE benchmark with a full atelier is run on this same frozen program: this work does not distort it.
4. A new film, with the new program, gives the true before / after: minutes, rounds, tokens written, tokens reread.
5. A difference under 20% is not called a gain.
