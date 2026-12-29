# MDE, a language and not a catalogue

Written on 28 December 2026, after rereading the person's requests. The text language that compiles into `film.json`, with the analysis of its strengths and weaknesses, is in [mde-dsl.md](mde-dsl.md). First part: what they want and what got in the way. Second part: the plan. Nothing in the second part is coded, except where it is written.

## 1. What the person wants

- Video content of any length, even more than an hour.
- Total freedom.
- An engine of their own, fast, on a modest PC.
- Not redrawing what has not changed.
- A format designed for AIs, and for motion design.
- Keeping a way out through WebGL.
- An atelier that learns by itself, empty at the start.
- Something beautiful, right away.
- Knowing what is going on.

## 2. What got in the way

1. **3D written by hand in WebGL.** 1,270 lines in `main` for one video, then again in NEXORA although the engine existed. That work did not serve the following videos.
2. **Requests changed without saying so.** The rule is now written in [plan-et-verite.md](plan-et-verite.md).
3. **Walls in the engine.** No word with volume, no deformation of an object, no material of your own, fixed thickness, a `voile` (veil) without shadow or reflection.
4. **A wordy format.** 451 animated pistons make 1.2 MB of positions, for lack of a formula.
5. **Motion blur that costs too much**: the picture is redrawn up to ten times.
6. **Too much time thinking and writing**: 11 minutes out of 25 for NEXORA.
7. **Answers that are too long, too technical**, and too many sentences about the limits.

## 3. The vision

> You describe. MDE makes. And what MDE does not know, you invent inside it.

- `mde.json` says **what is seen**. The engine decides **how** to compute it, with which memory and in which order.
- A ready-to-use item is a shortcut, never a wall: it is written in the same language as what the person writes.
- MDE knows the whole video in advance. That is its strength over a game engine: it knows what stays still, what is used later and what is no longer used.

### Four levels, mixed in the same scene

| Level | You write | Example |
| --- | --- | --- |
| 1 | A name | `"matiere": "laque"` |
| 2 | A formula | `"tourne": [0, "sin(t * 3.) * 40.", 0]` |
| 3 | A WGSL function | `"deforme": "./vague.wgsl"` |
| 4 | Your own drawing | `./mot.tsx`, with React, GSAP or WebGL 2 |

### What is taken from Rattle

[Rattle](https://github.com/anthropics/rattle) is Anthropic's research language, published on 17 December 2026. We do not write the engine with it: it only produces Linux programs and is not maintained. We take four ideas from it.

| Rattle | MDE |
| --- | --- |
| A function promises its result | A scene promises what must be seen: `garantit` |
| An error says what is missing and what to paste | An error gives the measurement, the cause and an attempted correction |
| Only what changed is checked again | Check one object or one moment, not the whole video |
| A promise is not weakened in order to succeed | The AI corrects the picture, never the rule; a change of rule is shown to the person |

These are checks on the picture, not mathematical proofs. None of them says whether it is beautiful.

## 4. The target format

Everything is added to the current format. A project of today must give the same picture tomorrow.

```json
{ "sol": "studio",
  "avec": { "volume": "S(0.4, 0.9, t)", "brille": "S(0.9, 1.3, t)" },
  "objets": [
    { "nom": "titre", "forme": { "mot": "brille", "epaisseur": "0.4 * volume" },
      "matiere": { "nom": "chrome", "rugosite": "1. - brille" },
      "deforme": "./vague.wgsl" },
    { "forme": "cylindre", "nombre": 451,
      "position": ["cos(i * 2.4) * sqrt(i) * .35", "sin(t * 3. - i * .02) * .8", "sin(i * 2.4) * sqrt(i) * .35"] }
  ],
  "garantit": { "titre.dans_image": true, "titre.silhouette": "> 0.7", "temps_par_image": "< 40 ms" } }
```

In a formula: `t` the second, `i` the number of the object, `n` how many there are, `temps` the beat, `son` the volume of the music, the names in `avec`, and the functions of the WGSL language.

## 5. The plan

A step is finished when its proof exists. Each step is judged on the same 10-second showreel and on training film 5.

| # | Step | Where | Proof |
| --- | --- | --- | --- |
| 1 | **Fast blur.** Count only what is visible, then one or two passes spread according to velocity | `rendu/vue.rs`, `rendu/passes.rs` | Showreel under 35 s, pictures compared with the ten passes |
| 2 | **Formulas.** A single reader, computed by the processor to place things, translated to WGSL for the shapes | new `formule.rs`, `scene.rs` | TIMING goes from 1.2 MB to less than 2 KB, same picture |
| 3 | **`nombre` and grouped objects.** Same shape and same material: a single draw call | `rendu/ouverture.rs` | 451 pistons: 1 call instead of 451 |
| 4 | **Every shape becomes a real mesh.** A formula or WGSL code fills the same list of points as a `.glb`: shadow, reflection and materials follow | `maille.rs`, `nuee.rs`, a compute step | The diamond that becomes a cube, with its shadow |
| 5 | **`mot`.** A real font, a thickness that changes, one letter per object, faces cut finely enough to deform | new `lettres.rs` | A 2 s word: flat, volume, shining, deformed, without a separate file |
| 6 | **`deforme` and a material of your own.** Two WGSL functions, checked before the render, with the faulty line | `shaders/scene.wgsl`, `matiere.rs` | Three styles without touching the engine: creature, painting, invented material |
| 7 | **`garantit`.** Measurements on the picture: frame, silhouette, contact with the ground, time. Error with cause and attempt | new `controle.rs`, answers of the MCP | Ten defects put in on purpose, how many are found and corrected without looking at a picture |
| 8 | **Not redrawing.** Set, shadows and reflections kept as long as nothing moves; a formula without `t` computed once | `rendu/` | Time of a scene with a still camera, before and after |
| 9 | **Long duration.** Chapters, resuming after a stop, memory limited to the current scene and the next | `packages/artistique`, `queue.rs` | Ten minutes, then an hour: time and memory recorded |
| 10 | **Memory from one moment to the next** (water, smoke, impacts). Saved steps to resume in the middle | after 4 and 9 | The same picture, reading from the beginning or from the middle |

**Order:** 1, 2, 3 first, because they serve all videos. Then 5 and 6 for creating. Step 4 carries 5 and 6: it comes just before them.

### What stays open

- **The danger of unknown code.** WGSL code reads no file, but it can block the graphics card: a maximum time per frame is needed. A `.tsx` component runs in a Chrome page: its access rights must be checked.
- **Going from one shape to another** when they do not have the same number of points, such as a word to a model.
- **2D and 3D under the same formulas**: the React layers already receive `t` and `temps`, not yet `avec`.

## 6. Training film 5

A one-minute video, made through the MCP, that uses everything MDE can do today. It shows where the walls are before coding. What it taught is noted at the end of this file and in `entrainement/HISTORIQUE.md`.

### What it taught

"Le point sur les i", made on 28 December 2026. An orange ball is the dot on the i of nine words, and each word shows a technique.

| Wall met | Step that removes it |
| --- | --- |
| Eleven `.glb` letters made separately | 5, `mot` |
| The deformed word had to be drawn in WebGL, 120 lines | 6, `deforme` |
| Changing material needs two copies of each letter | 2, formulas in `matiere` |
| 44 KB of positions for a ball that jumps over seven letters | 2, formulas |
| The tube of "ligne" has no shadow | 4, a real mesh |
| A word out of frame in the mountains, seen only in the preview | 7, `garantit` |

A silent shot of less than 1.5 seconds was refused. Since 28 December 2026, it is a simple warning, at the person's request. The render no longer silently lengthens these shots: three 3D shots of 0.5 s make 45 frames.
