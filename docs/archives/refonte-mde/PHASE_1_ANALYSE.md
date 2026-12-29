# Redesign of the MDE skill: phase 1, analysis

Date: 2026-12-27. Starting point: tag `v9`. No skill was changed.
Complements [the skills audit](../audit-v8/SKILLS_AUDIT.md) and [the v8 plan](../../architecture-v8/SKILLS_V8_BLUEPRINT.md), written before v9 and never applied.

## 1. Main findings

1. **The current skills do not describe v9.** They teach the formats v5 to v7. None cites `film_check`, `film_preview` or `film_render`.
2. **Some still push towards all-3D**: `motion-design-everything`, `motion-pacing-director` and `skills/mde/SKILL.md`.
3. **Claude Code does not detect the MDE skill.** It reads `.claude/skills/`, which does not exist here. `skills/` is read only by our MCP server.
4. **The rule contradicts success.** The profile `documentary.no-actor` asks for 25 to 40% of media; v9 has 63%. This gives only a warning, but the rule is to be reviewed.
5. **The sound depends on a third-party skill.** `packages/mde-render/src/audio.ts` reads its sound effects in `.agents/skills/media-use/`. Deleting this folder would break the render.

## 2. The v9 method

Measured on `project.mde8.json`: 5 acts, 12 sequences, 131 scenes, 194 beats, 82 media declared and all used.

| Step | Decision taken | Check |
| --- | --- | --- |
| 1. Voice | The audio sets the time; word-by-word alignment | Doubtful words corrected, then listened to again |
| 2. Breakdown | Acts, sequences, scenes, beats; one idea per scene; `say` copied word for word | `film_check` |
| 3. Function | Each beat has a role: figure, comparison, context, mechanism… | Documentary rules |
| 4. Picture | One real picture per scene: full screen, print beside the title, or tinted behind a diagram | List of the scenes without a picture |
| 5. Media | Search, sorting by eye on a sheet, licence, reframing, 24 frames/s | `.media.json` record per file |
| 6. Staging | Mood, set, underlined words; the engine chooses the transitions | The same transition three times refused |
| 7. Preview | One picture per scene, **looked at**; only the weak scenes are redone | `film_preview` with `scenes` |
| 8. Render | In pieces, with resuming | Check of the frames during the render |
| 9. Delivery | Audit of the file, pictures sampled, light copies | `audit-mp4 --deep` |

**What only looking found**: credits hidden behind the sets, a title placed on a face, a cryptocurrency screen to illustrate Japanese rates, pictures repeated too often. `film_check` announced zero errors.

**What the checks found**: videos shorter than their scene, three identical compositions in a row, an object out of frame.

## 3. Where the extra scripts come from

16 Python scripts, 1,760 lines, for v8 and v9. Each one fills in for a missing tool.

| Scripts | Lines | Real need | Where to put it |
| --- | ---: | --- | --- |
| `make-film.py` (v8, v9, copy from before the photos) | 1,275 | Write 194 beats without copying the JSON or the text by hand | Short writing tool in `mde-core`, exposed by the MCP |
| `make-corrections.py`, `second-listen.py` | 92 | Correct the words and listen to them again | Extend `align-narration.py` |
| `chercher`, `categories`, `sous`, `videos`, `choix` | 178 | Search and sort free media | Extend `search-stock-media.mjs` (phase 5) |
| `telecharger` | 29 | Download with limits, waits and licence | MCP tool of phase 5 |
| `preparer`, `photos-choisies`, `make-plans` | 159 | Reframe, tint, cut, write the record | A single media preparation tool |
| `planche`, `galerie` | 27 | See the candidates at a glance | Extend `contact-sheet.mjs` |

The light copies were made by hand with FFmpeg: same remedy, a delivery tool.

## 4. File management: what was wrong

- `v9-film` weighs 3.2 GB: 1.5 GB of finished films in four versions, 0.9 GB of prepared media, 0.8 GB of originals.
- Three preview folders, logs and intermediate JSON files without a cleaning rule.
- Versions kept by renaming (`-avant-photos`).
- `.media-cache/mde8` weighs 4.3 GB. These are render pieces, which the engine can redo.

## 5. Decision per skill

### Written for MDE

| Skill | Decision | What is kept, and where |
| --- | --- | --- |
| `mde` | Rewrite | The role of entry point |
| `mde-composition` | Merge | Safe margins, contrast → staging |
| `mde-animation` | Merge | Picture computable at any instant → staging |
| `mde-vector-design` | Merge | Logos without a box, attached lines → staging |
| `mde-storytelling` | Merge | No filler, density of the voice → story |
| `mde-quality-control` | Merge | Look before rendering → quality |
| `motion-qa-auditor`, `video-quality-control` | Merge | Audit of the final file → quality |
| `documentary-director`, `storyboard-architect` | Merge | Research first, arc in acts → story |
| `motion-pacing-director` | Merge then discard | Alternation of calm / dense; not the 3D |
| `motion-design-everything` | Merge then discard | "The brief wins"; not the 3D |
| `editorial-tech-motion` | Keep as a style | Optional style |
| `three-dimensional-motion`, `motion-animation`, `motion-art-direction` | Discard | Already covered or contradicted by the engine |
| `remotion-engineering` | Discard | Remotion is not used |
| `artistique-sdk` | Keep for now | Only guide to the old engine, still useful for code and sites |
| `motion-studio-workflow` | Discard | Replaced by the v9 method |
| `component-intelligence`, `project-analysis`, `performance-optimization`, `token-efficiency`, `documentation-maintenance` | Take out of MDE | Concern the Motion Studio software, not the films |

### From elsewhere

| Skill | Size | Licence | Decision |
| --- | ---: | --- | --- |
| `hyperframes` | 2 MB | Apache-2.0 | Take up ideas from `review.md`, `motion.md` and `story.md`, then remove |
| `hyperframes-docs` | 129 MB, 1,435 files | Apache-2.0 | Remove: documents another engine |
| `media-use` | 3 MB | Apache-2.0; sounds under the Pixabay licence | Move the sounds used, then remove |
| `reverse-any-video` | < 1 MB | Apache-2.0 | Remove: paid service of another engine |
| `impeccable` | 3 MB | Apache-2.0 | Keep: serves the portal and `.codex/hooks.json`, not the films |

Taking up an idea by rewriting it is allowed. Copying a passage requires keeping the licence and reporting the change. Each borrowing will go into `CREDITS.md`.
The Pixabay sounds can be used in a film. Their redistribution as separate files in a public repository is to be checked before phase 3.

**Ideas to take up from HyperFrames**: describe each picture in one sentence, as a stranger would; note a defect with its instant, its cause and its fix; check readability at the size of a phone; never give yourself a mark out of ten.

## 6. Proposed structure

```text
skills/mde/
├── SKILL.md            entry point, 150 lines at most: when, steps, rules
├── references/
│   ├── recit.md        breakdown, functions, breathing space
│   ├── mise-en-scene.md  placement, camera, sets, transitions
│   ├── medias.md       search, licence, sorting, preparation
│   ├── qualite.md      check, look, correct
│   ├── fichiers.md     tree, names, versions, cleaning
│   └── format.md       generated from the code
├── styles/             optional styles
└── exemples/           small projects compiled by the tests
.claude/skills/mde/SKILL.md   short pointer for Claude Code
.agents/skills/mde/SKILL.md   short pointer for the other agents
```

A single skill, and not four as planned by the v8 plan: you want a self-contained skill, and the agent thus has only one way in. The thresholds with figures stay in `documentary.rules.json`.

For each film:

```text
films/<nom>/
├── brief.md            request, audience, duration, decisions
├── film.json           the project, single source of the film
├── voix/               audio, transcription, corrections
├── sources/            downloaded originals, with their record
├── medias/             prepared files, redone from the sources
├── sorties/            v01.mp4, v01.telephone.mp4…
└── tmp/                previews and logs, can be erased at any time
```

Rules: no script in a film folder; numbered versions; `tmp/` emptied after delivery; `medias/` and the cache rebuilt as needed.

## 7. Points settled in phase 2

1. **Three benchmark tasks fall outside the v9 format.** The 3D website, the code comparison and the free scene have no dedicated object in `film_elements`. Proposal: keep them and score them as they are, so that the baseline shows this gap.
2. **The tokens used.** The `claude` command is not installed in the terminal. The measurement will have to go through the sessions of the application; if it cannot be read there, `tokensUsed` will be `null`, with the reason.
3. **The visual score.** An AI that scores its own work is not reliable. Proposal: a fixed grid, scored by a fresh session that does not know the version, and you as a last resort.
