# Plan for the engine, after the showreel made twice

On 28 December 2026, the same 10-second film was made with the Rust engine, then with Three.js 0.188 and WebGL 2. Same letters, same movements, same camera, same music, same motion blur rule. Small PC: HD 620, 8 GB. Everything is in `benchmark/analysis/showreel/`.

## What was measured

The whole film, startup and encoding included, three runs:

| | Rust engine | Three.js |
|---|---:|---:|
| 10 s film, 1080p, 300 frames | 87, 92 and 93 s | 64, 65 and 69 s |
| Peak memory | 902 MB, plus 351 MB for FFmpeg (one measurement) | 980 MB, all of Chrome included |

**Three.js is faster by about 27%.** Per shot, in milliseconds per frame:

| Shot | Engine, with blur | Three.js, with blur | Engine, without blur | Three.js, without blur |
|---|---:|---:|---:|---:|
| 1. WEIGHT, six letters | 194 to 198 | 159 to 193 | 42 | 23 |
| 2. TIMING, 458 objects | 486 to 519 | 280 to 318 | 79 | 37 |
| 3. FLOW, 240,000 grains | 217 to 241 | 209 to 240 | 38 | 68 |
| 4. DEPTH, tube and polished floor | 217 to 232 | 155 to 180 | 40 | 36 |
| 5. CLAUDE, twenty-one objects | 134 to 171 | 99 to 111 | 34 | 21 |

The "with blur" columns include the encoding, the "without blur" columns do not. Without blur, the first 24 frames of each shot; a single run. Three.js "without blur" does not include the return of the frame to the processor, the engine does.

## Where the time comes from

1. **Motion blur.** The whole picture is redrawn 4 to 8 times on average, 10 at most. This is about four fifths of the time.
2. **A hidden object still counts.** In FLOW, the ball disappears at 0.06 s but still raises the number of passes. Without it, the same shot goes from 258 to 44 ms per frame.
3. **One draw call per object.** 451 identical pistons make 451 calls, because each one has its own `cles`. One pass of this shot costs the card 36 ms, against 15 to 20 for the others.
4. **About 6 ms per pass outside the timed steps.** The cause is not proven: waiting for the driver or separate submission of each pass.

## What the pictures show

- **Better in the engine:** reflections of the lacquered tube, a franker orange, a background that has depth, sparkle of the grains.
- **Better in Three.js:** deeper blacks on the letters, shadow and reflection of the tube, no pink halo around the ball on the blue.
- **Missing from the engine:** letters with volume. They had to be made separately.

## The plan

Each step is measured before and after with this same film. A step that gains nothing, or that damages the picture, is removed. The gains are estimates, except the first, already tried.

| # | Step | Where | Expected gain | Check |
|---|---|---|---|---|
| 1 | Count for the blur only what is visible at that moment | `rendu/vue.rs` | FLOW: about 5 times faster | same pictures, to the grain |
| 2 | Blur by velocity: one or two passes, then each pixel spread along its movement | `rendu/passes.rs`, new step, a velocity buffer | film towards 25 to 35 s | compare with the 10 passes: rotation, objects that cross, edges |
| 3 | Group objects of the same shape and the same material into a single call | `rendu/ouverture.rs` | TIMING: pass from 36 to about 20 ms | same pictures |
| 4 | A single submission to the card per frame, instead of one per pass | `rendu/passes.rs` | up to 6 ms per remaining pass; to be proven | `MDE_3D_CHRONO` timer |
| 5 | A `mot` (word) shape: text, font, thickness, one letter per object | new `lettres.rs` | no more files to make | a word written in `film.json` |
| 6 | The tube and the solid veils have a shadow and a reflection | `shaders/nuee.wgsl`, shadow and reflection steps | quality | DEPTH shot |
| 7 | Deeper blacks, halo without a false colour | `shaders/fin.wgsl`, `scene.wgsl` | quality | WEIGHT and TIMING |
| 8 | A movement written as a formula (`onde`, `ressort`) instead of hundreds of keys | `scene.rs` | a 1.2 MB shot in a few lines, fewer tokens | TIMING rewritten |

**The goal:** the same film in less than 35 seconds, so twice as fast as Three.js, without losing beauty. If step 2 does not hold its quality, we keep several passes, fewer of them, with a small spread between them.

Recommended order: 1 and 2 first, they carry almost all the gain. Then 5, which is what is most missing for creating.

## Done on 28 December 2026

| Shot | Before | After |
|---|---|---|
| WEIGHT | 190 ms | 157 ms |
| TIMING | 513 ms | 325 ms |
| FLOW | 183 ms | 85 ms |
| DEPTH | 194 ms | 178 ms |
| CLAUDE | 124 ms | 109 ms |

A single run, without encoding; the noise is 5 to 15%.

- **Steps 1, 3 and 4 done.** For step 3, the gain comes from drawing from the nearest to the farthest, not from the number of calls.
- **Reservation:** FLOW at 1.80 s is about 3% lighter (similarity 0.980), same look to the eye.
- **Tried and removed:** switching off 4× MSAA when the blur has at least 4 passes. Much faster, but the edges turn into staircases.
- **Not tried:** blur by velocity (step 2), and redrawing only the area that moves.

## Redoing the measurement

```powershell
node benchmark/analysis/showreel/mesure.mjs
```

Three to four minutes, with nothing else open. The shots and the videos are not in Git: `node benchmark/analysis/showreel/scenario.mjs` and `son.mjs` make them again first. `film-moteur.mjs` and `film-three.mjs` redo one side only. `MDE_3D_CHRONO=1` shows the time of each step, the number of moments blended and the processor time. `THREE` gives the folder of Three.js if it has moved.
