# Fast 3D and 2.5D engine

Working branch: `moteur/3d-rapide`. State: plan written on 27 December 2026, engine written and connected to the films on the 28th.

## Goal

MDE is self-sufficient. A film with 3D or 2.5D is made quickly, on a small PC, without losing quality.
Blender, Sketchfab or another outside tool stays possible, never mandatory.

## Where we start from, measured

Film "Dark in Nubia", 13,830 frames in 1920×1080, on a Core i5-7300U with its HD 620 graphics chip and 8 GB:

| What was measured | Value |
| --- | --- |
| Time per frame | about 385 ms |
| Total time | a little over an hour and a half |
| Processor in use | half a core out of four |
| FFmpeg | less than 1% |

The processor waits. The graphics card computes each point of the picture by moving step by step through the scene ("raymarching"), and starts all over again at the next frame. Godot, on the other hand, draws triangles that are already prepared and keeps its shadows from one frame to the next.

**Target**: 40 ms per frame on this same PC, which is ten minutes for this film.

## The path

```text
request ──► common scene (camera, lights, objects, photo planes)
                 │
                 ├─ camera almost still          ──► 2.5D planes        the fastest
                 ├─ camera that turns            ──► triangles + shadows
                 └─ material impossible otherwise ──► point-by-point computation
                 │
                 ▼
        frames in the graphics card ──► video encoder, without going through JPEG
```

The person and the AI describe what they want to see, never the technique: a photo in planes, a place with `scene-3d`, or a point-by-point computation in a component of their own.

The common scene is written in `film.mdsl`; the engine receives it compiled. A model made elsewhere comes in as glTF, whether it comes from Blender, from Sketchfab or from a disk.

## The lots

A lot is finished when the test bench proves it: faster **and** just as beautiful (see "The quality rule").

| Lot | Content | State |
| --- | --- | --- |
| 0 | Test bench, comparison of A against B | done |
| 1 | Live portal, power settings, ready-to-use 3D components | done |
| 2 | Lighter point-by-point computation, for `monde-3d` which stays in the atelier | partly done: the empty space is crossed at small size |
| 3 | Triangles and shadows | done, directly in the Rust engine and not in the page |
| 4 | Almost still sets turned into 2.5D planes, by themselves | not done: at 36 ms per frame, the need has almost disappeared |
| 5 | Frames handed directly to the encoder, without JPEG | done for `scene-3d` |
| 6 | Rust engine (`crates/ms-scene`), with `wgpu` | done |
| 7 | glTF import | done; Blender bridges: not done, a `.glb` is enough |

## The Rust engine

`crates/ms-scene` gives a program, `moteur-3d`. A film uses it through the `scene-3d` component; the page [scene-3d.md](../../.agents/skills/mde/references/scene-3d.md) of the skill says everything a scene accepts.

```bash
cargo build --release -p ms-scene
target/release/moteur-3d --lieu temple --vers temple.mp4 --duree 4     # try without a film
target/release/moteur-3d --help
```

### How a frame is made

1. `scene.rs` reads the JSON, completes it with its place, refuses what is wrong, and puts each thing in position at the requested second.
2. `rendu/` keeps what the camera sees, the nearest first, and draws repeated objects in one go: sun shadows at three distances, shadow of the first lamp, reflection of the ground, darkened hollows, light, mist, sky, glow, grain.
3. The card places the page's picture (titles, drawings) on top, then converts the colours to video colours (NV12).
4. The frame goes to FFmpeg through a separate thread. Three frames are on their way at once: the card and the encoder work at the same time.

`scripts/render-artistique.mjs` keeps a single engine open for the whole film (`packages/artistique/src/moteur-3d.ts`). The page says once which frames change; only those are photographed. The memory of a scene depends on the program and on the files it opens.

### How the code is organised

Rust has no inheritance: an object is a structure, and a shared behaviour is a trait.

| File | Role | To add |
| --- | --- | --- |
| `formes.rs` | the shapes, one line per shape in `FORMES` | a shape: one line and one function |
| `matiere.rs` | the materials | a material: one line; a new look: a kind in `scene.wgsl` |
| `nuee.rs` | points, strokes, veils | a shape: its name, and its function in `nuee.wgsl` |
| `rendu/passes.rs` | the steps of a frame, each an object that follows the `Etape` trait | an effect: an object, added to the `ETAPES` list |
| `rendu/noyau.rs` | the card's programs, kept from one scene to the next | |
| `encodeur.rs` | the frames going to FFmpeg | |
| `service.rs` | the orders received from Node, one per line | an order: a value of `Ordre` |

A step says when it happens: at each part of a blurred frame, or only at the first or the last.

Microsoft's recent compiler prepares a scene in 1 s instead of 4 to 7. It is looked for next to the program, then in the Windows kit, Edge and Chrome. `MDE_3D_DXC` gives another one. Without it, everything works, more slowly.

### Everywhere

Direct3D 12 on Windows, Vulkan on Linux, Metal on Mac (never tried). Without a graphics card, Windows imitates one: it is slow, but correct.

| Level | Machine | What changes |
| --- | --- | --- |
| `leger` | no graphics card | smaller shadows, no darkened hollows |
| `normal` | integrated chip like the HD 620 | everything |
| `large` | dedicated card | finer shadows and reflections |

`MDE_3D_NIVEAU` forces a level, `MDE_3D_SANS_CARTE=1` does without the card, `MDE_3D_CHRONO=1` says the time of each step, `MDE_MOTEUR3D` gives another program.

### Measured

The old drawing (`reference`) against the engine, on 28 December 2026, same PC, one pass, one 1920×1080 frame ready to encode:

| Scene | Before | Engine | Difference |
| --- | --- | --- | --- |
| desert | 387 ms | 40 ms | −90% |
| pyramids | 140 ms | 36 ms | −75% |
| statue | 121 ms | 33 ms | −73% |
| sea | 135 ms | 38 ms | −72% |
| studio | 104 ms | 34 ms | −68% |
| temple | 109 ms | 35 ms | −67% |
| city | 110 ms | 42 ms | −62% |
| mountains | 114 ms | 50 ms | −56% |

The pictures are not made of the same points (similarity from 0.56 to 0.93): they were looked at side by side. Memory goes up, from 223 to 724 MB at most.

In a real film the encoding and the titles must be added: count 50 to 75 ms per frame, and 90 ms for each frame where a title moves.

### Against Three.js

Measured on 28 December 2026 on the small PC (HD 620), 90 frames in 1080p, one run per value. Three.js 0.188 with WebGL 2, in Chrome; "direct output" encodes in the page, without titles on top.

| Scene | Engine before | Engine | Three.js, direct output | Three.js, page photo |
|---|---:|---:|---:|---:|
| Studio: gold, ball, plinths | 5.0 s | 4.7 s | 6.5 s | 9.1 s |
| 2,000 boxes | 6.4 s | 6.5 s | 7.4 s | 10.9 s |
| 300,000 points | 20.9 s | 8.1 s | 9.8 s | 12.7 s |

The time is that of the finished video, startup included. Drawing alone stays faster in Three.js on the first two scenes (12 and 22 ms against 30 and 32 ms); it is equal on the points (55 ms). The two measurements do not contain the same thing: the engine's includes the return of the frame to the processor.

On a real film with a lot of movement, it is the opposite: 92 s against 69 s. Motion blur redraws everything up to ten times. Measurements and what follows: [plan-moteur.md](plan-moteur.md).

What mattered:

- A point is computed once, then read by its four corners, instead of eight computations. It is drawn after the smoothed picture, without four samples per pixel, except if the scene has glass or a veil.
- One frame ahead is enough: with three, the driver blocks in bursts of up to 80 ms and nothing goes faster.
- The turn of a tube follows that of the point before. Restarted from zero, it swung all at once: those were the seams of the ring.
- A matt surface does not look for the studio lamps in its reflection.
- Vulkan always stops the program on this Intel driver: Direct3D 12 remains the choice on Windows.

### What it does not do

- Studio lighting (`reflets`) costs from 40 to 250 ms per frame depending on what moves up close, against 40 for a place.
- No text with volume, no flowing water, no smoke, no fabric.
- People are silhouettes: from a distance or from behind.
- A `.glb` model arrives without its animations.
- One `scene-3d` per scene, always in the background.
- Linux needs a Vulkan driver (`mesa-vulkan-drivers`).

## The quality rule

The bench draws the same scene with A (the reference) and B (the candidate), at the same moment, then compares the two pictures.

| Verdict | Condition |
| --- | --- |
| Won | B is at least 5% faster, and the similarity (SSIM) is at least 0.97 on every scene |
| To look at | B is faster, but a scene changes its look: a person or the orchestrator compares the pictures |
| Refused | B is slower, or a picture is empty |

A different technique never gives the same points. "To look at" is therefore not a failure: it is the A | B sheet that decides.

## First measured gains, in the page

Crossing the empty space at small size first (variant `allege`), on the reference PC, on 27 and 28 December 2026. One frame = drawing and capture.

| Scene | Before | After | Difference | Similarity |
| --- | --- | --- | --- | --- |
| pyramids | 197 ms | 96 ms | −51% | 0.979 |
| sea | 206 ms | 135 ms | −35% | 0.976 |
| planes | 92 ms | 61 ms | −33% | 0.999 |
| desert | 524 ms | 368 ms | −30% | 0.947, to look at |
| studio | 125 ms | 92 ms | −27% | 0.999 |
| statue | 133 ms | 101 ms | −24% | 0.974 |
| mountains (redone, a single pass) | 139 ms | 114 ms | −18% | 0.990 |
| city | 107 ms | 97 ms | −9% | 0.985 |
| temple | 133 ms | 122 ms | −8% | 0.979 |

The 40 ms target is reached by the Rust engine, not by the page.

## The whole render, faster without visible loss

28 December 2026, reference PC (i5-7300U, HD 620), six shots of Dark in Nubia, 30 frames each, the old program against the new one. One frame = drawing, reading and sending to the encoder.

| Shot | Before | After | Difference |
| --- | --- | --- | --- |
| ouverture (engine) | 536 ms | 285 ms | −47% |
| eclat | 357 ms | 166 ms | −53% |
| kerma | 234 ms | 122 ms | −48% |
| reisner (photo) | 185 ms | 94 ms | −49% |
| meroe (engine) | 561 ms | 321 ms | −43% |
| ferlini | 957 ms | 450 ms | −53% |

Preparing a shot takes longer: the program first compares three frames with a real photo.

- **Raw pixels** (`packages/artistique/src/direct-picture.ts`): the page is drawn in a canvas, converted to NV12 by the card and sent as is to FFmpeg. A page too different from its photo goes back to the photo by itself. `--pictures photo` forces the old way.
- **Memory**: the browser kept 12 MB per frame, which is 2.7 GB after 200. It cleans up every 20 frames: 0.6 GB after 400.
- **Tight shapes** (`serrees`, on by default): an object whose box is far away is not computed. Same picture to the point; desert −75%, pyramids −8%.
- **Cones without neighbouring blocks** (`voisins: 0, pas: 300`, off by default): even faster, and more accurate on the crests. But if the distances of a place are overestimated, the defect becomes squares (monument of the "kandake" shot). To switch on only after looking at the shot.
- **Removed**: over-relaxation (from −11 to +10% depending on the scene), noise read from a texture (1 to 3 s more at opening, stays on trial under `table`).

Redo the measurement: `node scripts/bench-rendu.mjs --film <film.mdsl> --cas <cas.json> --scenes a,b --images 45 --passes 3`.

## Using the bench

```bash
node --experimental-strip-types scripts/bench-3d.mjs                        # the reference against "allege"
node --experimental-strip-types scripts/bench-3d.mjs --a reference --b allege --scenes temple,mer
node --experimental-strip-types scripts/bench-3d.mjs --a allege@origin/main --b allege   # before against now
node --experimental-strip-types scripts/bench-3d.mjs --a reference --b moteur             # the page against the Rust engine
```

The result is in `tmp/banc-3d/`: `rapport.html` (the pictures side by side), `rapport.json`, `rapport.md`.
A variant is a file in `benchmarks/moteur-3d/variantes/`. A scene is a file in `benchmarks/moteur-3d/scenes/`.

## GitHub Actions

`pipeline.yml` tries the engine three times: its tests, the bench `reference` against `moteur` on a brand new Linux machine (task "Contrôler · moteur 3D"), and a 3D scene in the film made by the package to download. These machines have no graphics card: only the presence of a correct picture counts, not the milliseconds.

## Working with the agents

See [orchestration.md](orchestration.md).
