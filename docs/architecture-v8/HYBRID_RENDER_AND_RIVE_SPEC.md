# MDE v8: Hybrid render and Rive

- Status: **approved on 2026-12-26**. Parts 1 to 4 are so in part: see the [lot 2 report](LOT_2_REPORT.md).
- Depends on [ARCHITECTURE_V8.md](ARCHITECTURE_V8.md) (format, IR, ticks). The identifiers `V5-`, `V6-`, `RIV-`, `REN-` refer to [the audit](../archives/audit-v8/AUDIT_COMPLET.md).

## 1. The 2.5D stage

One sequence = one Chrome page = one `SpatialStage`. All the objects of the sequence live there, on depth planes, in front of a single camera.

| Plane `z` | Content | Technique |
|---|---|---|
| 0 | Background, material | CSS |
| 1 | Clip, photo, document | `<canvas>` fed frame by frame |
| 2 | Short 3D | Transparent WebGL canvas |
| 3 | Charts, texts, diagrams | DOM / SVG |
| 4 | Actors | Transparent Rive canvas |
| 5 | Subtitles, act marker | DOM, **outside the camera** |

Plane 5 never moves: a subtitle stays readable whatever the movement.

**Three nested boxes per object**, each with a single owner:

```html
<div data-obj="chart">      <!-- position: written by the stage -->
  <div data-motion>         <!-- entrance, exit, magic move: written by the stage -->
    <div data-content>      <!-- inner drawing: written by the component -->
```

An entrance effect can therefore no longer erase the position of an element. This is the fundamental fix of the v5 badge (V5-01).

**Render loop**

```ts
async function renderAt(tick: Tick) {
  stage.applyTracks(tick);        // positions, opacities, camera: pure functions of the tick
  await media.showFrame(tick);    // exact video frame
  actors.advanceTo(tick);         // fixed steps
  scene3d.draw(tick);
  await stage.settled();          // everything is painted before the capture
}
```

Forbidden in the stage: `Date.now()`, `Math.random()`, `requestAnimationFrame`, CSS animations, freely playing `<video>`, fonts loaded from the network.

## 2. Camera by intention

```ts
cameraIntent: {
  mode: 'hold' | 'push' | 'pull' | 'track' | 'reveal' | 'rack';
  subject: string;                         // object key, or "chart.fr"
  framing: 'wide' | 'medium' | 'close';
  transitionStyle?: 'smooth' | 'snappy' | 'cut';
  continuity?: 'carry' | 'reset';          // default: carry
}
```

| Mode | Meaning | Use |
|---|---|---|
| `hold` | Fixed frame | Leave time to read |
| `push` / `pull` | Move closer / move away | Insist / put back in context |
| `track` | Go from one subject to the next | Link two ideas |
| `reveal` | Widen to bring an element in | Comparison, reversal |
| `rack` | Shift focus from one plane to another | Foreground / background |

**Resolution**
1. Read the measured box of the subject.
2. Compute the zoom so that it takes up the intended share: `wide` shows the whole space of the idea (no zoom, so that the frame does not breathe at each caption), `medium` 45–65%, `close` 65–80% of the limiting dimension.
3. Keep the safe area (5% per edge) and 25% of free space.
4. Start again from the previous position **and speed**, to avoid jolts.
5. Duration of the movement: 0.6 to 1.8 s depending on the distance.
6. Check the whole trajectory at each frame, not only the arrival. Failure → `MDE8_FRAMING_IMPOSSIBLE`, with the faulty frame.

No roll. The perspective tilt is limited to 6° and reserved for the 2.5D stage.

## 3. Magic Move

Two objects share a `sharedKey`. The first is `morph-carrier`; the second receives.

| Pair | What happens |
|---|---|
| Same kind (text → text, photo → photo) | Position, size and colour interpolated; short cross-fade of the content |
| `number` → bar, point or share of a chart | The figure travels to the label, the shape grows from it |
| `photo` / `clip` → thumbnail | Continuous reframing, without distorting the picture |
| Other pair | **Compilation error**, with the list of possible pairs |

- Duration 0.5 to 0.9 s, straddling the end of one beat and the start of the next.
- Text is never stretched: its font size is recomputed.
- Scope: **one sequence**. Between sequences, continuity goes through a match in composition (§ 7).
- Final contract: the carried object coincides with its destination to within 1 px.

## 4. Video and photos

- The frames are extracted beforehand by FFmpeg, at the project's frame rate, then shown one by one. No free playback, so no lost frame.
- The extraction cache is limited to the window of the segment and released afterwards.
- **The loop with a freeze disappears** (V5-03): if a clip is shorter than its screen time, the compilation fails and proposes another shot or a shorter beat.

**Mandatory record for each media file** (`*.media.json`):

```json
{
  "sha256": "…",
  "origin": "URL of the source page",
  "author": "…",
  "license": "CC-BY-SA-4.0",
  "attribution": "…",
  "subjects": ["rue", "passants"],
  "checkedBy": "human",
  "burnedInText": false,
  "logo": false,
  "identifiablePeople": false
}
```

- Without a known licence, the media file is refused.
- `must` (storyboard) must be covered by `subjects`.
- `checkedBy` is `human` or `vision-model`. A check by an AI produces a warning as long as a human has not confirmed it, at least before the final render.
- A generated picture is allowed as an illustration, never presented as archive footage.

## 5. Surgical 3D

Three uses only: `relief` (material, relief), `emblem` (object as symbol), `data-to-world` (a piece of 2D data already read becomes a scene).

- 8 s at most per shot, 1 WebGL context at a time, released at the end of the shot.
- Data with a figure always keeps its 2D reading on screen or just before.
- `three` is already installed (0.188.0). It replaces the home-made WebGL engine, whose automatic set hid the subject (V6-05).
- No object added by the engine without being in the storyboard.
- **The 3D lot is the last.** If the pilot extract is good without it, it stays switched off.

## 6. Rive

### Actual state

No `.riv` in the repository, and the current loading does not wait for the `load()` promise (RIV-01). v8 starts again from a new adapter, on the installed version of `@rive-app/canvas-advanced` (2.61.0). As long as no rig is validated, `kind: "actor"` is refused with a clear message, **without a replacement character**.

### Specification of the master rig (to hand to its creator)

| Layer | Input | Type | Values |
|---|---|---|---|
| Body | `pose` | enum | `neutral`, `explain`, `point-left`, `point-right`, `think`, `react` |
| Face | `emotion` | enum | `neutral`, `curious`, `concerned`, `surprised`, `confident` |
| Mouth | `viseme` | number | 0 to 8 |
| Gaze | `lookX`, `lookY` | number | −1 to 1 |
| Micro-life | `breath`, `blink` | number | 0 to 1, driven by MDE |
| Identity | `skin`, `hair`, `outfit`, `accessory` | enum | Variants of the rig |
| Colours | `primary`, `secondary` | color | Project tokens |

- An *artboard* named `Actor`, a *state machine* named `Main`, a *view model* named `ActorVM`.
- The layers must be independent: changing emotion does not restart the pose.
- **No random transition** in the file.
- No resemblance to a real person.

### Contract

At the first import, MDE reads the properties of the `.riv` and produces `*.rive.json`: names, types, values, fingerprint. The compiler compares each request with this file.

- Input absent or of the wrong type → `MDE8_RIVE_INPUT_MISMATCH`, compilation refused.
- Different fingerprint → contract to be regenerated.

### Deterministic time

- The actor advances in fixed steps of `1/fps`, in this order: apply the inputs of the tick, then `advanceAndApply(1/fps)`, then draw.
- A *state machine* keeps a state: you cannot jump directly to a frame. To start a segment in the middle, **all the steps since the actor's entrance are replayed, without drawing**.
- Blinks come from a seed computed on the key of the object.
- **Acceptance test**: frame 200 obtained continuously and by replay must be identical.

### Lip synchronisation

Without phonemes, we do not claim to have any. Two declared levels: `viseme` if the alignment provides the phonemes, otherwise `energy` (opening according to volume). The report states which one was used.

### WASM memory

| Object | Sharing | Release |
|---|---|---|
| WASM module | 1 per page | Closing of the page |
| `File` | 1 per `.riv`, counted | `unref()` |
| `Artboard`, `StateMachineInstance` | 1 per actor | `delete()` |
| `ViewModelInstance` | 1 per actor | A single release; `delete()` or `unref()` to be settled by a test |

- Release in the reverse order of creation, in a `finally`.
- Maximum 3 simultaneous actors.
- **Leak test**: 200 create / release cycles; the WASM memory must stop growing after the first 20.

## 7. Segmented render, 30 to 60 min

```text
IR → segments of 10 s max → Chrome → segment.mp4 + segment.json
                                          ↓
                     assembly without re-encoding → master audio added once
```

**Splitting.** A sequence is cut into segments of 10 s at most, at exact frame boundaries. As the state depends only on the tick, two neighbouring segments join without a visible difference; a test compares the joining frame in both render modes.

**Joining sequences.** Clean cut by default. A fade becomes a small dedicated segment. If FFmpeg fails, **the render stops with the error**: no more silent fallback (REN-03).

**Fingerprint of a segment**: useful IR of the segment, content of the media and fonts, versions of the stage, of Chrome and of FFmpeg, profile. Anything that changes the picture changes the fingerprint.

**Resuming after an incident**
1. Write into `segment.tmp`, check the number of frames, then rename.
2. The journal `render.jsonl` notes each finished segment.
3. On restart, the journal is reread, the files are checked and only what is missing is rendered.

**Cache**
- A segment of the current render is **pinned**: never deleted (REN-01).
- Cleaning takes place after a successful render, on the oldest, including intermediate files (REN-04).
- Before starting, MDE estimates the space required and refuses to begin if it is lacking.

**Parallelism.** A single Chrome by default on this machine (2 cores, 7.9 GB). A second one is allowed only with more than 3 GB free, and if the test bench proves a gain. The browser is replaced every 20 segments.

**Profiles**

| Profile | Size | Frames/s | Validation | Use |
|---|---|---|---|---|
| `draft` | 640×360 | 12 | Errors shown, visible banner | Rhythm |
| `preview` | 1280×720 | 24 | Blocking | Pilot extract |
| `production` | 1920×1080 | The project's | Blocking | Delivery |
| `final` | 1920×1080, higher quality | The project's | Blocking + frames checked | Master |

The IR stays identical between profiles; only the sampled frames change.

## 8. Audio

- A single master track, added at the end. No audio per segment, so no accumulated drift.
- The length of the film is that of the narration, in ticks.
- Check: audio / video offset ≤ 1 frame at the end and at 5 points spread out.

**Word alignment: a prerequisite not met today.** None of the Python alignment packages tested (`whisper`, `faster-whisper`, `whisperX`) is present, and the blueprint of training film 3 has words only for the first 30 seconds (GOV-06).

| Option | Advantage | Limit |
|---|---|---|
| Local tool such as `whisper.cpp` (recommended) | Free, private, a single pass per film | Installation and a model to download, with your agreement; speed to be measured here |
| Online service | Fast | Paid, the voice leaves the machine |
| Manual correction | No dependency | Realistic on 90 s, not on 60 min |

The format `transcript.aligned.json` does not depend on the tool:

```json
{ "audioSha256": "…", "sampleRate": 48000, "words": [{ "w": "dette", "start": 48000, "end": 67200, "confidence": 0.94 }] }
```

A word below 0.6 confidence cannot serve as an anchor without review.

## 9. Visual check

After each sequence, the stage captures the entrance, the middle and the exit of each beat, then checks:

| Check | Method |
|---|---|
| Overflow, collision, text too small | Real DOM boxes after the camera |
| Hidden subject | Overlap test on the upper planes |
| Contrast | Real pixels behind the text |
| Empty or frozen picture | Difference between frames |
| Forgotten object | Comparison between the IR and the visible objects |

Output: `qa.json` in the common diagnostics format, plus a contact sheet. The corrections are **proposed**, then applied by transaction; three attempts at most before handing back.

These checks do not judge the beauty of the film. A human review remains mandatory on the pilot extract.

## 10. Measured orders of magnitude

Measurements of the **current** engine, i5-7300U, `preview` profile, a single run:

| Measurement | Value |
|---|---|
| Start of a render | ≈ 12 s |
| Additional 2D frame | ≈ 0.115 s |
| Additional 3D frame | Not measurable: 31.3 s for 1 s of film, 28.6 s for 4 s |

Extrapolation: 60 min at 24 frames/s make 86,400 frames, which is about **2 h 45** for the 2D capture. It is slow but bearable thanks to resuming. The 1080p render will probably take longer; lot 0 will measure it.

Lead to test before optimising anything else: reuse the previous frame when nothing has changed.
