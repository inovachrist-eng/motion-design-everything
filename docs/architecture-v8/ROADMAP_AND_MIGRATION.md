# MDE v8: Roadmap and migration

- Status: **approved on 2026-12-26**. Lot 0 carried out, one criterion not met: [report](LOT_0_REPORT.md). Lot 1 carried out: [report](LOT_1_REPORT.md). Lot 2 accepted by the user ("it is already better"): [report](LOT_2_REPORT.md). Lot 3 carried out: [report](LOT_3_REPORT.md).
- Depends on [ARCHITECTURE_V8.md](ARCHITECTURE_V8.md), [HYBRID_RENDER_AND_RIVE_SPEC.md](HYBRID_RENDER_AND_RIVE_SPEC.md) and [SKILLS_V8_BLUEPRINT.md](SKILLS_V8_BLUEPRINT.md).

## 1. Rules of the path

- One lot = one branch, a written scope, tests, a proof. The next one starts only after your approval.
- Each lot keeps the old chain usable.
- Each rule is delivered with a valid example **and** an invalid example.
- No test disabled, no threshold loosened in order to pass.
- **No complete render before agreement on the 90 s extract.**

## 2. Before lot 0

| Prerequisite | Why |
|---|---|
| Save the work in progress in Git | 79 uncommitted entries before the audit, including the v7 engine: no way back is possible today |
| Agreement on the word alignment tool | The v8 format rests on it |
| Rights to the narration of training film 3 | The v5 clips came from a *Les Échos* video; the origin of the voice is to be confirmed before any distribution |

## 3. The lots

### Lot 0: Measurements and safety net

**Goal**: to be able to prove a gain.
- Reproducible test bench: time, RAM, disk, audio offset, on 2D and 3D, 3 runs each.
- Reference pictures of v6 and of what is left of v5.
- Isolated fixes of what exists: badge erased by `reveal`, silent FFmpeg fallback, cache cleaning before resuming.
- Latency test sensitive to load (`v7-oxide-hybrid.test.ts:106`) moved into the test bench, threshold kept.

**Accepted if**: difference between runs ≤ 15%, tests green, badge bug covered by a picture test.

### Lot 1: Core (format, IR, validator)

**Goal**: refuse a bad v6 before drawing anything.
- `packages/mde-core`: schema, ticks, IR, contracts, linter, diagnostics.
- Alignment of the pilot narration (90 s), reviewed by hand.
- Read-only v5/v6 adapter.

**Accepted if**:
- the converted v6 is refused by at least 4 distinct rules;
- the converted v5 is not refused on its register proportions;
- each error code has its invalid example;
- 60 synthetic min compile in less than 2 s, not counting text measurement;
- 60 min in ticks: zero offset.

### Lot 2: Continuous stage and Magic Move

**Goal**: show what the old engine cannot do. **This is the lot that decides what follows.**
- `packages/mde-stage`: planes, nested boxes, camera by intention, media frame by frame.
- Kinds: `number`, `text`, `quote`, `bar-chart`, `line-chart`, `flow`, `clip`, `photo`.
- One sequence of 20 to 30 s: figure → bar → photo → diagram.

**Accepted if**:
- no cut between the scenes of the sequence;
- carried object at ≤ 1 px from its destination;
- identical picture in continuous and segmented render (tolerance approved on 2026-12-26: at least 50 dB of PSNR, and no object shifted by more than one pixel);
- **you judge the sequence better than v5.** Otherwise we stop and go back to the design.

### Lot 3: Long render and visual check

**Goal**: hold 30 to 60 min without supervision.
- `packages/mde-render`: segments, journal, resuming, pinned cache, profiles.
- `packages/mde-qa`: measurements on the picture, `qa.json`, contact sheet.

**Accepted if**:
- forced stop at 50% then resume: no finished segment is recomputed;
- changing a scene recomputes only its segments and the neighbours concerned;
- 30 min load: memory stable after 5 min, audio offset ≤ 1 frame;
- 10 defects injected, 10 detected.

### Lot 4: Skills, MCP and 90 s pilot extract

**Goal**: prove the quality on the real subject.
- Three skills (without Rive), nine MCP tools.
- Search for free media and licence records.
- The first 90 seconds of "La dette japonaise est-elle magique ?" (Is Japan's debt magic?).

**Accepted if**: zero blocking errors, tests of § 9 of the blueprint passed, v5 / v6 / v8 comparison presented, **and your agreement**.

### Lot 5: Extensions and removal of the old chain

| Sub-lot | Condition |
|---|---|
| 5a. Complete film | Pilot extract accepted |
| 5b. Rive | A `.riv` that conforms to the specification |
| 5c. Short 3D | A real need that 2.5D does not cover |
| 5d. Removal of the old chain, of `ms-mde-core` and `mde-native` | A complete documentary delivered in v8, and your agreement before deletion |

### Dependencies

```text
Prerequisites → 0 → 1 → 2 → 3 → 4 → 5a → 5d
                        │
                        └── 5b (rig delivered), 5c (need proven)
```

The order puts the stage (2) before the long render (3): there is no point in industrialising a picture that does not convince.

## 4. Migration v5 / v6 → v8

`mde migrate --to v8` reads the old file, writes a **new** project and a report. The original is never changed.

| Old | v8 | Treatment |
|---|---|---|
| `scenes[]`, `chapters[].sequences[].scenes[]` | `acts → sequences → scenes` | Automatic; grouping into sequences proposed |
| `id` / `key` | `key` | Automatic, duplicates reported |
| `durationSec`, `atSec` | `say`, `on` | Automatic if the alignment exists; otherwise **to be completed** |
| `atWord: "pilot"` | — | Rejected |
| 2D layouts kept | equivalent `kind` | Automatic, following a table per layout |
| `cameraMove` | `camera.mode` | Proposal to review |
| `eye` / `target` waypoints | — | **Dropped**: no intention to extract from them |
| `monolith`, pillars | 2D data if a value exists | To be completed |
| Callouts | `text` / `number` | Proposal, limited to one subject per beat |
| Video clips | `clip` + record | Blocked without a file or licence |
| SVG characters | — | To be completed; no automatic equivalent |

**Honesty of the converter**: it recovers the text, the data and the order, not the staging. A converted project generally does not compile as is; the report lists what is missing.

**Old films.** They can still be rendered by the old chain until lot 5d, if their files still exist. This is already no longer the case for v5: 12 media are missing.

## 5. Targets with figures

"Current" comes from the audit or from the measurements of step 2; "target" is a commitment to be verified.

| Measurement | Current | v8 target | Lot |
|---|---|---|---|
| Objects kept from one scene to the next | 0 | ≥ 40% of the transitions linked within a sequence | 2 |
| `spatial-world` scenes in v6 | 15 out of 15 | 3D ≤ 10% of the time, without an actor | 1 |
| Real media | v5: 21.6% of video; v6: no video, ≈ 10% of photos (80.6 s) | 25–40%, without an actor | 4 |
| Shot without an event > 3 s (v5) | 52 scenes out of 52 | 0 apart from declared breathing spaces | 1 |
| 2D capture 720p | ≈ 0.115 s per frame | Not slower; ≤ 0.08 s aimed for | 3 |
| Resuming after a stop | Checks nothing | 0 finished segments recomputed | 3 |
| Memory | 0.9 GB at most, 10 s films | ≤ 2.5 GB, Chrome and FFmpeg included | 0 then 3 |
| Audio offset at the end of the film | 0 frames, 10 s films | ≤ 1 frame | 3 |
| Cache | 2.6 GB, partly never cleaned | Ceiling respected without losing an active segment | 3 |

The 0.08 s target is an ambition, not a forecast: if it is not reached, the long render remains possible.

## 6. Visual comparison v5 / v6 / v8

1. Same narration, same 90 seconds, same size.
2. v6 rendered by the old chain; v5 extracted from its existing video, since it can no longer be rendered.
3. Side-by-side video, plus a sheet of 30 pictures taken at the same moments.
4. Scores from 1 to 5: clarity, continuity, variety, readability, wish to go on watching.
5. v8 must win on at least 4 criteria out of 5 and come last on none.

## 7. Risks

| Risk | Probability | Response |
|---|---|---|
| Imprecise word alignment | Medium | Review of the anchors that are not sure; manual check on 90 s |
| Few relevant free media on the Japanese economy | High | Search test from lot 1; documents, maps and photos count too |
| Magic Move pleases less than expected | Medium | Decision at lot 2, before most of the spending |
| Render too slow | Medium | Resuming first, optimisation after measurement |
| No Rive rig | High | Already taken into account: profile without an actor |
| Linter too strict, worked around as in v6 | Medium | Rules tested on good and bad examples; proportions as warnings |
| Project too wide | High | Possible stop after lots 2 and 4, with a usable result |

## 8. Decisions awaited

| # | Question | Proposal |
|---|---|---|
| 1 | Unit of composition = continuous sequence? | Yes |
| 2 | Core in TypeScript only, `ms-mde-core` frozen? | Yes |
| 3 | Start without a character? | Yes |
| 4 | Free media only, with a licence record? | Yes |
| 5 | Install a local word alignment tool? | Yes, in lot 1, with your agreement on the download |
| 6 | Thresholds of the profile without an actor: editorial 45–65%, media 25–40%, 3D ≤ 10%? | Yes, to be reviewed after the pilot extract |
| 7 | Save the current work in Git before lot 0? | Yes |
