# Redesign of the MDE skill: phase 3, merge

Date: 2026-12-27. The new skill is [mde](../../../.agents/skills/mde/SKILL.md). The old ones were removed the same day, with the author's agreement.

## Benchmark result

Ten tasks, one fresh agent per task, two judges who do not know the version. Detail: `benchmarks/results/`.

| Measurement | Old skills | Single skill | Difference |
| --- | ---: | ---: | ---: |
| Successful tasks | 10/10 | 10/10 | = |
| Score of the films, out of 100 | 77.2 | 81.9 | +6% |
| Throwaway scripts per task | 1 | 0 | −100% |
| Tokens per task | 163,468 | 104,016 | −36% |
| Duration per task | 295 s | 290 s | −2% |

## Limits

- A single pass per task, and judges different from those of the baseline. The large gains come from tasks 01 (+18.5) and 07 (+18.5). Six other tasks go up by 0.5 to 5.5 points, task 10 goes down by 4.5.
- All the new films use the custom page. **The "film with a voice" part (`mde/v9`), made for long documentaries, is therefore not measured here**: only its example is checked by the tests.
- Task 06 takes twice as long as before.
- Task 01 was redone: its first try had revealed a defect in the check of the imports, fixed before the ten measurements.
- Defects that remain: tick marks, credits and small texts still borderline for a phone.

## Fixed in the engine

- A scene page in error stops the render, instead of giving an empty picture.
- The checks recognise the data read by a page.
- `sfx: false` really cuts the sound effects. Fixed **after** the measurements; checked on a render.
- Still to be fixed: a cut of duration 0 is still faded over 0.18 s, according to trial 02.

## Skills removed

All remain in the Git tag `v9`. To take one back: `git checkout v9 -- <path>`. Eight media files that were not in Git are archived outside the repository.

| Group | Skills |
| --- | --- |
| Merged into `mde` | `mde-composition`, `mde-animation`, `mde-vector-design`, `mde-storytelling`, `mde-quality-control`, `documentary-director`, `storyboard-architect`, `video-quality-control`, `motion-qa-auditor`, `motion-pacing-director`, `motion-design-everything`, `editorial-tech-motion` |
| Overtaken by the engine | `motion-animation`, `motion-art-direction`, `three-dimensional-motion`, `remotion-engineering`, `motion-studio-workflow` |
| From another engine | `hyperframes`, `hyperframes-docs` (129 MB), `reverse-any-video` |

Added to these are four old sheets of `skills/mde/references`: `architecture`, `layouts-and-mcp`, `rendering-and-qa`, `schema-reference`.
The skills registry, its test and `CREDITS.md` were adjusted at the same time.

**Kept:** `artistique-sdk` (old engine), `impeccable` (portal), `media-use` (its sounds are used by the render), and `component-intelligence`, `project-analysis`, `performance-optimization`, `token-efficiency`, `documentation-maintenance`, which concern the Motion Studio software.
