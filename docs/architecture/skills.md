# MDE's skills and memory

Central document. It says how MDE's knowledge is organised, where its ideas come from, what was measured and what is left to do. The writing rules are in [SKILLS_SPECIFICATION.md](../SKILLS_SPECIFICATION.md).

## Four levels of reading

| Level | What the AI receives | When |
| --- | --- | --- |
| 1 | The description of `mde` and the MCP's short path | always |
| 2 | The essentials in ten lines through `project_create`, then `SKILL.md` and `film.md` in one go through `get_skill("mde/methode")` | a film begins |
| 3 | A page of `references/`, requested by its name | a precise need |
| 4 | `VISION.md`, `REPRISE.md`, entries of the atelier, `film.json` | that film |

A rule is written in only one place. A test refuses a page that `SKILL.md` does not announce, or that exceeds 9,000 bytes.

## The memory: the atelier

Empty at installation. Three distinct things, found by the same search:

| Where | Content | Who writes it |
| --- | --- | --- |
| The person's memory | entries kept, uses, searches without an answer | the AI, and the program |
| The projects | code written by hand, seen as `candidat` | nobody: the program rereads the folders |
| The library (`packages/atelier-depart`) | components lent by the software | this repository; never copied into the memory |

The strength of a link comes from the films: 0.2 after one film in common, 0.36 after two, 0.49 after three. Bad feedback weakens it. A search wakes up the neighbours over two steps, and what is linked to everything wakes up little.

A piece of knowledge is an entry `<type>s/<id>/<id>.md`, linked by `[[links]]`, readable in Obsidian. Its `id` never changes.

| Field | Meaning |
| --- | --- |
| `nom`, `resume`, `mots` | what it is, how to find it |
| `conditions`, `limites` | when to use it, what it does badly |
| `besoin` | what is copied with it |
| `etat`, `preuve` | `candidat`, `essai` or `valide`; what was seen or measured |
| `version`, `versions/` | the old version stays on the disk |
| `journal.jsonl` | uses, good and bad results |

Three guarantees, tested in `crates/ms-films/src/atelier.rs`:

- **"Validated" requires a proof.** Written by hand without proof or good feedback, the item stays a trial.
- **A new version starts again as a trial**, without inheriting the proof of the old one.
- **The conditions and the limits are passed on** to the new version if it says nothing about them.

## The cycle

Watch the film → find the weakest part → search the atelier → correct → watch again → `atelier_feedback` → `atelier_save` if it can be used again. A general rule goes into a page of the skill; a precise gesture goes into the atelier.

## The six repositories studied

Studied on 27 and 28 December 2026, in their code and not only their presentation. The first four were read in full. Taste Skill and Impeccable are made for websites and are very large: what was read is their main guide and, at least for their main rules, the pages on story, image idea, drawing, writing, movement, creation, critique and amplification. Their scripts, their template libraries and their web-specific pages were not studied.

| Repository | Licence | Its strength | Its limit | What MDE takes from it |
| --- | --- | --- | --- | --- |
| [hculap/skill-motion-graphic](https://github.com/hculap/skill-motion-graphic) | MIT | scored critique with a stopping rule, pure time | a single genre | the seven scores and the stop, `critique.md` |
| [mattypark/Motion-graphics-skill](https://github.com/mattypark/Motion-graphics-skill) | none | resume file, voice first | 54 KB in a single file | principles only, rewritten: `REPRISE.md`, order of the sound |
| [iart-ai/motion-design-skills](https://github.com/iart-ai/motion-design-skills) | MIT | one language of movement per film | many similar pages | the movement sentence, durations and distance, `animation.md` |
| [iamsaipreetham/motion-design-skills](https://github.com/iamsaipreetham/motion-design-skills) | MIT | five precise recipes, table of defects | the same blocks repeated five times | `recettes.md`, `volume.md`, `defauts.md` |
| [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) | MIT | refusal of the generic, comparison with peers | websites only | `dessin.md`, the strong moment drawn from a fact, the thing that travels, writing tics. Installed for the web |
| [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | Apache-2.0 | seven leads beyond the cliché, stronger without more effects | websites only | `direction.md`, quick trials and "stronger" in `critique.md`. Installed for the web |

### Comparison

| Subject | Common to the repositories | Contradiction | MDE before | MDE now |
| --- | --- | --- | --- | --- |
| Direction | refuse the generic | ready-made styles against a style drawn from the subject | already strong | the subject decides; a way of moving is added |
| Story | one idea per shot | | already strong | the record of a scene |
| Animation | curves, offset, anticipation | free bounce against forbidden bounce | almost nothing with figures | `animation.md`; the spring for a single object |
| 3D | three-point light, contact shadow | | camera only | `scene-3d.md`, `volume.md`, `monde-3d` |
| Sound | voice first, rise then hit | −14 against −16 LUFS | one line | `son.md`; between −16 and −14 |
| Defects | table "what is seen, cause, correction" | | scattered | `defauts.md` |
| Critique | look at the pictures again several times | scores against no score | five questions | scores to choose what to correct, never as proof |
| Resuming | state file | journal that grows against a file rewritten | absent | `REPRISE.md`, rewritten, twenty lines |

## Extensions installed in Claude Code

`impeccable@impeccable` 4.13.21 and `taste-skill@taste-skill` 2.6.0, for the user, through the marketplace. A single installation route, so no duplicate. They are used for **web pages**; films follow `mde`.

Good to know: both set hooks that run during the work, and Impeccable downloads its engine into `%USERPROFILE%\.impeccable`. `.agents/skills/impeccable` remains the copy read by the other agents; Claude Code does not read it.

## What changed on 28 December 2026

- Seven new pages: `animation`, `dessin`, `son`, `volume`, `recettes`, `defauts`, `scene-3d`.
- Story, direction and critique completed: strong moment drawn from a fact, writing tics, seven leads, trials without words and without sound.
- Five small skills of the software brought together in one, `logiciel-motion-studio`, with all their rules.
- Two components set in JSON, drawn from the film "Dark in Nubia": `photo-eclairee` and `signes-graves`.
- One measured lesson: `shader-rapide-et-propre`.
- Mountains redone in `monde-3d`: the high peaks grew in the wrong place.

| Measurement | Before | After |
| --- | --- | --- |
| Skills in the registry | 7 | 3 |
| Read automatically at the start of a film (guide, not counting tastes), in characters | 8,598 | 8,952 in the package |
| Pages on request | 13, 45,389 characters | 20, 72,873 characters |
| Time per 3D frame, eight places and the planes | 100 | 49 to 92 in the page, 10 to 44 with `scene-3d`, see [moteur-3d.md](moteur-3d.md) |

## What is not proven

- No whole film has yet been made by a weak AI with these new pages. The effect on quality therefore remains an expectation, not a result.
- `photo-eclairee` and `signes-graves` were looked at in a twenty-second test film, not in a delivered film: they stay on trial.
- An improved starter entry is not updated for a person who already has it: only new entries arrive.

## Next improvements

1. The test that counts: the same subject given to a weak AI, with the old and the new guide (`scripts/agent-bench.mjs`), watched without knowing which is which.
2. Music and ambiences computed by MDE, from the sounds of the film "Dark in Nubia".
3. Update the starter entries that the person has not changed.
