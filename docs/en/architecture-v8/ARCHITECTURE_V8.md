# MDE v8: Architecture

- Status: **approved on 2026-12-26**. No v8 code exists.
- Date: 2026-12-26. Builds on [AUDIT_COMPLET.md](../archives/audit-v8/AUDIT_COMPLET.md); the identifiers `GOV-`, `V5-`, `V6-`, `RIV-`, `REN-`, `AUD-` refer to it.
- What follows: [render and Rive](HYBRID_RENDER_AND_RIVE_SPEC.md), [skills](SKILLS_V8_BLUEPRINT.md), [roadmap](ROADMAP_AND_MIGRATION.md).

## 1. Decisions

| # | Decision | Reason |
|---|---|---|
| D1 | **The unit of composition becomes the sequence**, a continuous stage that contains several scenes | Today, one scene = one page = one MP4: no object can pass from one to the other (V5-05) |
| D2 | **The author writes neither seconds nor coordinates.** They quote the spoken text and declare intentions | Removes fictitious anchors (GOV-06) and the blind camera (V6-02) |
| D3 | **A single compiler-validator, in TypeScript** | See § 3 |
| D4 | **The rules are measured on what is displayed**, never on a name chosen by the author | This is the flaw that produced v6 (GOV-01) |
| D5 | **Only the engine writes the transformations** of the objects | Eliminates the class of bugs of the central badge (V5-01) |
| D6 | **v8 works without a character.** Rive is switched on when a valid `.riv` exists | No rig available (RIV-04) |
| D7 | New packages beside what exists, no rewrite in place | The v5 chain stays usable to the end |

## 2. The 6 layers

```text
1 Authoring     mde/v8 (JSON) · atomic SDK · MCP
      ↓
2 Compiler      parse → types → references → audio alignment → measurement → resolution → IR in ticks
      ↓
3 Validator     structure · time · space · documentary linter
      ↓
4 Choreography  camera · magic move · placement (called by the compiler)
      ↓
5 Runtime       2.5D stage · video · Rive · short 3D → segments → MP4
      ↓
6 Visual QA     key frames · diagnostics · patch → back to 1
```

| Layer | Location | Input → output | Forbidden |
|---|---|---|---|
| 1 | `packages/mde-core/authoring`, `apps/mcp-server` | intention → `mde/v8` | Computing a position or a time |
| 2–4 | `packages/mde-core` | `mde/v8` + measurements → IR + diagnostics | Launching Chrome or FFmpeg, reading the clock |
| 5a | `packages/mde-stage` (browser) | IR + tick → picture | Making a staging decision |
| 5b | `packages/mde-render` (Node) | IR → segments → MP4 | Changing the IR |
| 6 | `packages/mde-qa` | IR + pictures → diagnostics | Correcting silently |

`mde-core` is a library of pure functions. Disk access, `ffprobe`, Chrome and audio alignment go through **probes** supplied as input. The whole compiler can therefore be tested without a browser.

## 3. Rust / TypeScript boundary

**Measurements** (i5-7300U, 2 cores, one short series):

| Step | Cost |
|---|---|
| TypeScript validation of the whole v5, without disk | 33 ms on the first pass, 2 to 3 ms afterwards |
| 2D capture, per frame | ≈ 0.115 s, plus ≈ 12 s of startup |
| Complete v6 render | ≤ 0.133 s per frame, from the file dates |

Even at worst, validating weighs 33 ms against about 40 minutes of render. Porting this core to Rust would save no visible time, and maintaining two validators has already created diverging rules (RUST-01).

| | Role in v8 |
|---|---|
| **TypeScript** | Format, compiler, IR, validator, linter, choreography, stage, render, MCP |
| **Rust, unchanged** | Existing control plane: `ms-api`, `ms-db`, `ms-runtime`, `ms-metrics`, `ms-analyzer`, `ms-worker-host` |
| **Rust, taken out of the path** | `ms-mde-core` and `mde-native`, frozen then removed in lot 5 |

**What would reopen the question**: compiling a 60 min project in more than 2 s, or more than 5% of the render time. As the IR is pure JSON produced by pure functions, a port would remain possible without touching the format.

The useful ideas of Rust are kept as **rules of the compiler**: ownership, lifetime and guaranteed release (§ 7).

## 4. `mde/v8` format

Four levels: `acts → sequences → scenes → beats`.
- **Act**: a part of the story. **Sequence**: a continuous stage, 15 to 60 s. **Scene**: one idea. **Beat**: one visual intention, 2.5 to 6 s.
- **`say`**: the exact extract of the narration. The compiler deduces start and duration from it. Put end to end, the `say` texts must cover the whole text: an omission or a duplicate is an error. An empty `say` is an **interlude**: it occupies the silence between two words; several interludes in a row share it.
- **`on`**: the word that triggers an action inside the beat.

### v8 example

```json
{
  "$schema": "mde/v8",
  "title": "La dette japonaise est-elle magique ?",
  "tokensRef": "./tokens.mde.json",
  "transcriptRef": "./audio/transcript.aligned.json",
  "profile": "documentary.no-actor",
  "assets": {
    "tokyoStreet": { "src": "./media/tokyo-street.mp4", "manifest": "./media/tokyo-street.media.json" }
  },
  "acts": [{
    "key": "prologue",
    "sequences": [{
      "key": "paradox",
      "scenes": [
        {
          "key": "shock-number",
          "idea": "La dette japonaise atteint un niveau hors norme",
          "beats": [{
            "key": "number",
            "say": "La dette publique du Japon représente 207 % de son PIB.",
            "function": "figure",
            "show": [
              { "key": "debt-jp", "kind": "number", "value": 207, "unit": "% du PIB",
                "place": "center", "size": "hero", "on": "207 %",
                "lifecycle": "morph-carrier", "sharedKey": "jp-debt" }
            ],
            "camera": { "mode": "hold", "subject": "debt-jp", "framing": "close" }
          }]
        },
        {
          "key": "compare-france",
          "idea": "C'est presque le double de la France",
          "beats": [
            {
              "key": "bars",
              "say": "En France, on est à 112 %.",
              "function": "comparison",
              "show": [
                { "key": "chart", "kind": "bar-chart", "unit": "% du PIB", "source": "À renseigner",
                  "data": [
                    { "id": "jp", "label": "Japon", "value": 207, "sharedKey": "jp-debt" },
                    { "id": "fr", "label": "France", "value": 112, "on": "France" }
                  ],
                  "place": "main", "lifecycle": "ephemeral", "exitMotion": "recede" }
              ],
              "camera": { "mode": "reveal", "subject": "chart.fr", "framing": "medium" }
            },
            {
              "key": "street",
              "say": "Et pourtant, à Tokyo, personne ne panique.",
              "function": "context",
              "show": [
                { "key": "tokyo", "kind": "clip", "asset": "tokyoStreet",
                  "must": ["rue", "passants"], "place": "full",
                  "lifecycle": "ephemeral", "exitMotion": "cut-with-scene" }
              ],
              "camera": { "mode": "push", "subject": "tokyo", "framing": "wide" }
            }
          ]
        }
      ]
    }]
  }]
}
```

The text of the `say` fields illustrates the format; it will have to use the real transcription. `"source": "À renseigner"` (to be filled in) would make the compilation fail, on purpose.

### Before / after, same idea

| | v5 | v6 | v8 |
|---|---|---|---|
| Link between `207 %` and the chart | None, two pages | None, a card and a block | `sharedKey: "jp-debt"`: the figure becomes the bar |
| Time | `durationSec: 10.99`, `atSec` | `atSec: 0.8`, `atWord: "pilot"` | Sentence and word quoted, resolved or refused |
| Camera | `cameraMove: "zoom-in"`, entrance effect | 23 `eye`/`target` waypoints | `mode` + `subject` + `framing` |
| Position | Fixed by the layout | `[240, 0, -1760]` | `place: "main"` |
| End of life | Cut | `exitSec`, abrupt disappearance | `lifecycle` + `exitMotion` |

### Allowed values

- `function`: `figure`, `comparison`, `trend`, `context`, `testimony`, `mechanism`, `question`, `statement`, `rupture`.
- `place`: `full`, `main`, `center`, `left`, `right`, `inset`, `lower`. The real rectangles come from the tokens and the format (16:9 or 9:16).
- `size`: `hero`, `title`, `body`, `label`.
- `exitMotion`: `recede`, `slide-out`, `collapse`, `dissolve`, `cut-with-scene`.
- `kind`: the 2D layouts kept become kinds of objects (`bar-chart`, `line-chart`, `donut`, `balance`, `flow`, `matrix`, `timeline`, `tree`), plus `number`, `text`, `quote`, `clip`, `photo`, `document`, `actor`, `scene3d`.

An unknown field is an error. So is a hexadecimal colour: you quote a role (`accent`, `ink`…).

## 5. Compilation

| Phase | Work | Typical failure |
|---|---|---|
| 1. Parse | Strict schema | `MDE8_UNKNOWN_FIELD` |
| 2. Types | Data required depending on `kind` | `MDE8_CHART_MISSING_SOURCE` |
| 3. References | Assets, camera subjects, `sharedKey` in pairs | `MDE8_SHAREDKEY_UNPAIRED` |
| 4. Alignment | `say` and `on` → ticks | `MDE8_WORD_NOT_FOUND` |
| 5. Measurement | Chrome probe: real boxes of the texts and panels, local fonts loaded | `MDE8_FONT_MISSING` |
| 6. Resolution | Placement, camera, trajectories, entrances and exits | `MDE8_FRAMING_IMPOSSIBLE` |
| 7. Contracts | `requires`, `invariants`, `ensures` | `MDE8_CONTRACT_*` |
| 8. IR | Tracks in ticks, resources, segments, fingerprints | — |

Phase 5 is essential: without a real text width, no overflow check is honest. Its results are cached by text, font and size.

## 6. IR and time

**240,000 ticks per second**, always integers.

| Base | Ticks per unit |
|---|---|
| 24 / 25 / 30 / 60 frames/s | 10,000 / 9,600 / 8,000 / 4,000 |
| 23.976 / 29.97 frames/s | 10,010 / 8,008 |
| 48 kHz audio sample | 5 |

One hour makes 864,000,000 ticks: exact in JavaScript, without drift. Seconds exist only for display. A frame `n` corresponds to the tick `n × ticksPerFrame`, never to a sum of durations.

```ts
type Tick = number; // integer, checked at construction

interface IrProject {
  schema: 'mde/v8-ir';
  fps: { num: number; den: number };
  totalTicks: Tick;
  sequences: IrSequence[];
  resources: IrResource[];
}

interface IrSequence {
  key: string;
  start: Tick;
  end: Tick;                  // exclusive
  objects: IrObject[];
  camera: Track<CameraPose>;  // resolved trajectory
  moves: IrMagicMove[];
  segments: IrSegment[];      // ranges of frames to render
}

interface IrObject {
  key: string;
  kind: string;
  register: 'editorial' | 'media' | 'actor' | 'spatial3d'; // deduced, never declared
  owner: string;              // owning beat
  life: { enter: Tick; settled: Tick; exitStart: Tick; exit: Tick };
  lifecycle: 'ephemeral' | 'morph-carrier' | 'act-anchor';
  z: number;                  // depth plane
  box: Track<Rect>;           // box measured then resolved
  opacity: Track<number>;
  slots: Record<string, Rect>;
}
```

A `Track` is a list of keys in ticks with a named easing. The state at tick `t` is a **pure function of `t`**: this is what allows rendering by segments and resuming.

## 7. Life cycle and ownership

| `lifecycle` | End of life | Rule checked |
|---|---|---|
| `ephemeral` (default) | Leaves with its beat or its scene | `exitMotion` mandatory; `exit` ≤ end of the scene |
| `morph-carrier` | Becomes another object | Exactly one destination object, in the next scene |
| `act-anchor` | Discreet act marker | Only one at a time, reserved area, no overlap, end = end of act |

**Resources.** Each video, Rive instance, 3D context or font has an owner and a window `[acquire, release)`. The compiler refuses:
- a use outside the window;
- a resource without an owner or without a use;
- a simultaneous peak above 2 videos, 3 Rive actors or 1 3D context.

The load test then checks that the runtime released as many resources as it acquired.

## 8. Contracts

The current expression engine (`contract-engine.ts`, without `eval`) is reused and extended.

| Type | Checked | Example |
|---|---|---|
| `requires` | Before resolution | A `bar-chart` has a unit, a source and at least 2 values |
| `invariants` | At each key of the IR | No important text outside the safe area |
| `ensures` | After resolution | At the end of a *magic move*, the carried object coincides with its destination (≤ 1 px) |

The contracts live with each kind of object, in the code. The author can neither disable nor loosen any of them.

## 9. Validator

### Structure, time, space (blocking)

- **Structure**: orphan key, dummy value, unused or absent asset, non-existent Rive input.
- **Time**: `say` not covered, word not found, beat outside 1.5–8 s, impossible overlap.
- **Space**: text outside the area, text under 22 effective px at 1080p, collision between objects that are not parents, subject hidden by more than 5%, single word on the last line of a title.

### Documentary linter

**The only source of the thresholds is `packages/mde-core/rules/documentary.rules.json`**; this table explains it, and the skills will show a generated copy.

| Rule | Threshold | Measured on | Level |
|---|---|---|---|
| Share of 3D | ≤ 15% of the film, ≤ 8 s per shot | Screen time | Error |
| 3D without a role | `purpose` among `relief`, `emblem`, `data-to-world` | Object | Error |
| Data in 3D without a 2D reading | Forbidden | Object | Error |
| Share of editorial and data | 35–45% | Screen time | Warning |
| Share of real media | 20–30%; error below 10% | Screen time | Warning / error |
| Share of actors | 15–25% | Screen time | Warning |
| Same composition in a row | ≤ 2 beats | Measured signature: kinds, areas, framing | Error |
| Same dominant kind | ≤ 25% of the beats of an act | Displayed objects | Warning |
| Frozen shot | ≤ 3 s without **a change of content or a motivated movement** | IR | Error |
| Breathing space | ≤ 5 s, one per minute at most, `statement` or `rupture` | IR | Exemption from the previous rule |
| Camera without a motive | Every movement cites a new subject or a triggering beat | IR | Error |
| Oscillation | More than one move back in 10 s, without a sequence cut between the two | Resolved trajectory | Error |
| Free space | ≥ 25% of the picture, except full frame | Measured boxes | Warning |
| Linked scenes | ≥ 40% of the transitions within a sequence carried by a *magic move* or a tracking shot | IR | Warning |

**Profile `documentary.no-actor`** (current default): the actors' share is redistributed to editorial **45–65%** and media **25–40%**; the 3D ceiling goes down to **10%**. These three figures are my proposal.

**Checking the rules themselves**: the converted v6 must be refused by at least 4 distinct rules. v5 (editorial ≈ 60%, video 21.6%) must not be refused on its proportions: too much 2D warns, too much 3D blocks.

### Details added in lot 1

- `until: "scene"` extends an object to the end of its scene; by default it leaves with its beat.
- `reviewed` on a word of the transcription: checked by ear, it is accepted despite low confidence. `generated` on a media record: a picture that is not real.
- The camera never zooms out below 1: a text therefore cannot go below 22 px. Free space is guaranteed by the areas, without a dedicated rule.
- Lot 2: `check` estimates the text widths; `render` measures them in Chrome before compiling.
- Lot 2: each unlinked idea has its own location on the stage. To go there, a `track` is needed; a `hold` is refused.
- Lot 2: an element of a chart or a diagram can cite a word from a later beat of its scene, if the object has `until: "scene"`.
- With `check`, the text widths are **estimated**. The single word at the end of a title is therefore only a warning, and the hiding of the subject will be checked in the browser (lot 3).
- The dominant kind rule applies from 8 beats per act; below that, a percentage makes no sense.

## 10. Diagnostics

```json
{
  "code": "MDE8_TEXT_OUT_OF_SAFE_AREA",
  "severity": "error",
  "category": "spatial",
  "sceneKey": "compare-france",
  "objectKey": "chart.fr",
  "propertyPath": "acts[0].sequences[0].scenes[1].beats[0].show[0]",
  "rootCause": "The label \"France\" overflows by 38 px on the right during the reveal movement.",
  "measured": { "overflowPx": 38, "atTick": 1840000 },
  "suggestedFix": { "intent": "Widen the framing", "patch": [{ "op": "setCameraIntent", "scene": "compare-france", "beat": "bars", "framing": "wide" }] }
}
```

- `measured` is mandatory for a temporal or spatial error.
- `suggestedFix` **never proposes to change register** (lesson of GOV-04).
- `--allow-invalid` disappears. A draft can be rendered with errors, but only in the `draft` profile, with a visible banner.

## 11. SDK and MCP

Every change goes through a transaction: `{ baseRevision, ops[] }` → compilation → new revision, or refusal without effect.

| Operation | Effect |
|---|---|
| `upsertScene`, `removeScene`, `moveScene` | Structure |
| `upsertBeat`, `splitBeat` | Breakdown |
| `upsertObject`, `removeObject` | Content |
| `setCameraIntent` | Camera |
| `bindMagicMove`, `unbindMagicMove` | Continuity |
| `replaceAsset` | Media |

The MCP server exposes about fifty tools. The v8 path has **nine**: `mde_guide`, `mde_create`, `mde_read`, `mde_apply`, `mde_check`, `mde_preview`, `mde_render`, `mde_status`, `mde_media_search`. The old ones stay available until lot 5, without being presented by default.

## 12. Out of scope

Visual editor, distributed render, optimised vertical format, generation of `.riv` files, new synthetic voice. The format leaves them possible.
