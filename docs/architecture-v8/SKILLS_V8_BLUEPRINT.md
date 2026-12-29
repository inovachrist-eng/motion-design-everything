# MDE v8: Blueprint of the skills

- Status: **approved on 2026-12-26**. No skill has been created, changed or removed.
- Follows [SKILLS_AUDIT.md](../archives/audit-v8/SKILLS_AUDIT.md); format and rules in [ARCHITECTURE_V8.md](ARCHITECTURE_V8.md).

## 1. Principles

1. **A rule with a figure exists in only one place**: `documentary.rules.json`. The skills receive a generated table of it, never copied by hand.
2. **A skill teaches how to choose; the compiler enforces.** No list of prohibitions that the machine can already check.
3. **No skill cites a function absent from the engine.** A test compiles each JSON example.
4. **No prohibition without a real way out.** The old rule "SVG character forbidden" left only 3D.
5. **A single source location**: `skills/`. The other agent folders receive a generated copy.
6. **Short**: 150 lines per skill at most, details in `references/`.

## 2. Organisation

```text
skills/mde/SKILL.md                     way in: which skill, in which order
skills/mde-documentary-director/        narration → acts, scenes, beats, registers
skills/mde-spatial-choreographer/       placement, camera, continuity
skills/mde-rive-character-director/     actors; active only with a validated .riv
skills/mde-visual-auditor-repair/       diagnostics → corrections
```

Order: `director` → `choreographer` → (`rive`) → `mde_check` → `auditor-repair`.

| Skill | May change | Does not touch |
|---|---|---|
| Director | Acts, scenes, beats, `show`, assets | `camera`, `sharedKey` |
| Choreographer | `camera`, `place`, `size`, `lifecycle`, `sharedKey`, `exitMotion` | Narration, data |
| Rive director | `pose`, `emotion`, gaze of the actors | The rest |
| Auditor | What the diagnostic cites | Rules, thresholds, profile |

## 3. `mde-documentary-director`

**Description (trigger)**: "Turns an aligned narration into an `mde/v8` documentary breakdown. To use to create or restructure an MDE documentary."

### Method

1. **Read the whole text** before writing a scene. Sum up the thesis in one sentence.
2. **Cut into acts** following the reversals of the story.
3. **Cut into sequences** of 15 to 60 s: one mental place, one question.
4. **Label each sentence** with its cognitive function.
5. **Choose the register** with the matrix below.
6. **Write the beats**, `say` quoted word for word.
7. **Look for the media** and fill in their record. Nothing convincing: change the planned picture, do not invent a source.
8. **Reread the visual curve** (§ 3.3), then run `mde_check`.

### 3.1 Function → register

| `function` | What the viewer must do | First choice | If unavailable | To avoid |
|---|---|---|---|---|
| `figure` | Remember a number | `number` alone, large | Number on a plain photo | Number in a 3D block |
| `comparison` | See a gap | `bar-chart`, common scale | `balance` | Two cards side by side |
| `trend` | Follow a change | Annotated `line-chart` | `timeline` | Bars without an axis |
| `context` | Know where they are | Real `clip` or `photo` | Map, document | Generated picture presented as real |
| `testimony` | Hear someone | `quote` + source | Original document | Invented face of a real person |
| `mechanism` | Understand a chain of events | `flow` built step by step | `tree`, `matrix` | Complete diagram all at once |
| `question` | Wonder | Short `text`, a lot of empty space | `think` actor | Question mark icon |
| `statement` | Remember an idea | `text` on a calm background | Held photo | Paragraph |
| `rupture` | Be surprised | Clear change of register or scale | Visual silence ≤ 5 s | Piling up of effects |

A Rive actor (`explain`, `react`) complements `mechanism`, `question` and `testimony` when the profile allows it. It comments; it never replaces data.

### 3.2 Example

> "The Bank of Japan holds about half of this debt."

| Bad | Good |
|---|---|
| Two 3D monoliths, "BoJ" and "Debt", camera in orbit | The `jp-debt` bar already on screen splits in two; the BoJ half takes colour on the word "half" |

### 3.3 Breathing space

Score each beat from 1 (calm) to 3 (dense), then check:
- never more than three 3s in a row;
- at least one 1 per minute;
- a change of register at least every 20 to 30 s;
- each act ends on a calm beat or a question.

These markers help with rereading. Only the linter's rules block.

### 3.4 Ethics

- All data carries its source; otherwise it does not go on screen.
- No drawn portrait of a real person with words attributed to them. The sourced quotation is used.
- An illustration never passes for archive footage.

## 4. `mde-spatial-choreographer`

**Description**: "Sets the placement, the camera and the continuity of an `mde/v8` storyboard that is already broken down."

### Method

1. **One subject per beat.** If there are two, one becomes secondary (`size: "body"`) or the beat is cut.
2. **Keep 25 to 35% of free space.** An element is removed before a font is reduced.
3. **Link the scenes of a sequence**, in this order of preference: carried object (`sharedKey`), tracking shot to the next subject, clean cut.
4. **Choose the camera last.**
5. **Give every object an exit.**

### When to move the camera

| Situation | Mode |
|---|---|
| It is necessary to read or compare | `hold` |
| A detail becomes the subject | `push` |
| The detail takes back its place in the whole | `pull` |
| The next idea is beside it | `track` |
| An element out of frame changes the meaning | `reveal` |
| Two planes answer each other | `rack` |

**Test**: complete "the camera moves because…". If the answer is "to make it lively", choose `hold`.

`hold` is not a fault: during that time, it is the content that changes (a bar grows, a word is accented).

### Continuity

- Carry an object only if it is **the same idea**: the figure that becomes its bar, the photo that becomes a thumbnail.
- An unsupported pair is an error: choose a tracking shot.
- A clean cut suits a `rupture`.

## 5. `mde-rive-character-director`

**Description**: "Directs the Rive actors of an `mde/v8` storyboard. Inactive if no validated `.rive.json` contract exists."

**Entry gate**: read the contract with `mde_guide`. Absent → answer that the actors are not available and stop. No replacement SVG, no 3D.

| Rule of acting | Reason |
|---|---|
| One intention per beat: one pose and one emotion | Two gestures in 3 s blur each other |
| The pose arrives 100 to 200 ms before the word | Natural effect |
| The gaze goes to the object of the beat | Guides attention |
| Off screen as soon as the data must be read | The actor does not compete with the chart |
| Back to `neutral` between two reactions | Avoids restlessness |

Blinks and breathing belong to the engine: the skill does not write them.

## 6. `mde-visual-auditor-repair`

**Description**: "Reads the diagnostics and contact sheets of an `mde/v8` project and proposes the minimal corrections."

### Loop

1. `mde_check`. Group the diagnostics by `rootCause`: one cause can produce ten of them.
2. Correct in this order: structure → time → space → story → style.
3. Apply **the smallest change** with `mde_apply`.
4. Run `mde_check` and `mde_preview` again on the scenes touched.
5. Three attempts on the same cause: stop, show the picture and explain.

### Looking at the pictures

For each beat, answer from the picture and not from the JSON:
- What is seen first? Is it the subject?
- Is the idea understood without the sound?
- Is an element cut off, hidden, unreadable or superfluous?
- What link with the previous picture?

### Forbidden

- Loosening a rule, changing profile or switching to `draft` to make an error disappear.
- Lengthening a beat to avoid the linter.
- Replacing one register with another only to satisfy a quota: go back to the Director.
- Announcing "fixed" without a new picture.

## 7. Rules with figures

The reference version is the table of § 9 of [ARCHITECTURE_V8.md](ARCHITECTURE_V8.md#9-validator), then `documentary.rules.json` once created. Each skill receives a generated block:

```markdown
<!-- mde:rules:start profile=documentary.no-actor -->
…generated table, do not change…
<!-- mde:rules:end -->
```

`docs:check` fails if a block differs from the rules file, **or if a kind of object exists in the code without being in the catalogue**: this second check would have reported the omission of `spatial-world`.

## 8. Anti-stagnation

| Bad reflex | Remedy |
|---|---|
| Making the camera oscillate | Make the content change |
| Adding labels | Cut the beat into two ideas |
| Changing layout at each scene | Keep the object and change what it shows |
| Extending a clip in a loop | Find a second shot or shorten |
| Renaming a kind to look varied | No effect: the rule measures the picture |

## 9. Checking the skills

| Test | Success |
|---|---|
| Examples | All the JSON compiles or produces the announced error |
| Contradictions | No hard-coded threshold outside the generated block |
| Triggering | 20 typical requests, at least 18 open the right skill |
| Effectiveness | 3 narrations of 90 s never seen before, 2 model sizes: zero blocking errors in 3 corrections at most |
| 3D drift | On these 6 storyboards: 3D ≤ 10%, no data only in 3D |
| Blind | Extracts compared without indication of the version by you, possibly a second viewer |

The last test settles it: a valid storyboard can still be boring.

## 10. What becomes of the current skills

The decision for each skill is in § 6 of [SKILLS_AUDIT.md](../archives/audit-v8/SKILLS_AUDIT.md). Planned order:

1. Create the new ones without touching the old ones.
2. Test them on the pilot extract.
3. Remove from the registry those that are replaced, moving them to `skills/_archive/`.
4. No permanent deletion without your agreement.

**The instructions that push towards all-3D stay active until then.** A documentary started before lot 4 with the current skills risks making v6 again.
