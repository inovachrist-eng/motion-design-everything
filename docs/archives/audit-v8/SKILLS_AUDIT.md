# MDE v8: Audit of the skills and prompts

Date: 2026-12-26. Scope: `skills/` (20 entries in the registry), 4 skills of `.agents/skills/`, `llms.txt`, MCP loader, and the validator's messages, which act as a prompt. The third-party skills (`hyperframes`, `impeccable`, `media-use`, `reverse-any-video`) were not reviewed.

## 1. Conclusion

- **The 3D drift is written in black and white** in three skills, then made mandatory by the validator.
- **The slideshow comes from a void**: no skill explains how to go from a sentence to a visual choice, nor how to link two scenes.
- **The instructions contradict each other**, so the agent follows the only one that blocks: the validator.

## 2. What produced the all-3D

| Source | Instruction | Effect |
|---|---|---|
| `.agents/skills/motion-design-everything/SKILL.md:23` | Prefer the continuous WebGL scene `spatial-world` to HTML slides | 3D becomes the default medium |
| `.agents/skills/motion-design-everything/SKILL.md:25` | `maxLayoutReuse <= 2` | 2D used up in a few minutes |
| `.agents/skills/motion-pacing-director/SKILL.md:12` | One event every 1.5 to 3 s, "6-DOF camera waypoint" as the first example | Oscillation ±1.6° every 2.2 s |
| `.agents/skills/motion-pacing-director/SKILL.md:14` | Replace every `editorial-svg` with `spatial-world`, dataviz or 3D spectrum | Disappearance of the characters |
| `skills/mde/SKILL.md:24` | "Continuous 3D space" listed as a documentary requirement | Applicable to any documentary |
| `skills/mde/SKILL.md:23` | Ban on *talking heads* and watermarked cuts, without a quota of real media | 0% of video |
| `packages/artistique/src/spatial-world-3d.ts:1256` | `whenToUse`: main narrative medium of documentaries | Relayed by layout discovery |
| `packages/artistique/src/validator-v7.ts:1206` | Expected: "spatial-world OR verified .riv actor" | Without a `.riv`, a single way out |

**Chain of events**: 2D layouts capped → characters banned → clips refused → `spatial-world` the only one left, without a ceiling → gratuitous camera movement accepted as rhythm.

## 3. What produced the v5 slideshow

| Gap | Finding |
|---|---|
| Translation sentence → picture | `mde-storytelling` holds in 5 rules, mostly prohibitions |
| Continuity between scenes | `editorial-tech-motion:12` speaks of an "infinite canvas", but the engine offers only cuts and fades. Instruction that cannot be applied. |
| Duration by intention | Beats of 3–8 s requested; the v5 scenes last 14.8 s on average and **all 52 exceed** the limit of 3 s without an event |
| Exit of the elements | No skill speaks of it |
| Choice of a clip | No instruction to check the content or the entry point |

## 4. Contradictions

| Subject | Version A | Version B |
|---|---|---|
| 3D | `motion-pacing-director:14`: replace with `spatial-world` | `motion-pacing-director:28`, same file: only `isometric-voxel` or Z layers |
| White background | `motion-art-direction:8`: `#FFFFFF` by default | `editorial-tech-motion:18`: never `#FFFFFF` |
| Blue | `motion-art-direction:8`: accent `#2563EB` | `motion-qa-auditor:13`: `#2563EB` = blocking error |
| Rhythm | `mde-storytelling:11`: 3–8 s | `motion-pacing-director:11`: 3 s maximum |
| Repetition | `documentary-director:15`: never twice in a row | `motion-design-everything:25`: twice in total |
| Engine | `remotion-engineering`, `storyboard-architect`: Remotion, 45–90 frames | Real engine: HTML + CDP. Remotion is not used. |
| Characters | `mde-vector-design:14`: use the SVG rig | `motion-design-everything:24`: forbid it |
| Version | `schema-reference.md` teaches `mde/v5` with `id` | The v7 validator refuses `id` |

## 5. Structural problems

- **SK-01 (P0)**: Two competing trees. The MCP registry does not list the skills of `.agents/skills`, although they are the ones that carry the 3D drift. Depending on the client, the agent receives a different doctrine.
- **SK-02 (P1)**: No single source: rules copied into `skills/mde`, `.agents/skills`, `llms.txt`, the manifests and the validator.
- **SK-03 (P1)**: `skills/mde/SKILL.md` contains absolute links `file:///d:/CODAGE/...`, broken elsewhere.
- **SK-04 (P1)**: The generated catalogue omits `spatial-world`, so its share and its limits do not appear there.
- **SK-05 (P1)**: No Rive skill.
- **SK-06 (P2)**: Ten skills of 9 lines describe, for the most part, an earlier system.
- **SK-07 (P1)**: The QA checks codes and formats, never "does this picture explain this sentence?".

## 6. Decision per skill

| Skill | Decision |
|---|---|
| `motion-design-everything`, `motion-pacing-director` | Replace with `mde-documentary-director` and `mde-spatial-choreographer` |
| `motion-qa-auditor`, `mde-quality-control`, `video-quality-control` | Merge into `mde-visual-auditor-repair` |
| `documentary-director`, `mde-storytelling`, `storyboard-architect` | Merge into `mde-documentary-director`; keep the preliminary research and the arc in acts |
| `mde-composition`, `mde-animation`, `three-dimensional-motion`, `motion-animation` | Merge into `mde-spatial-choreographer`; keep `f(t)` and safe areas |
| `mde-vector-design` | Keep icons and connectors as reference; remove the characters part |
| — | Create `mde-rive-character-director`, **only when a `.riv` exists** |
| `editorial-tech-motion` | Keep as an optional style, without global rules |
| `mde` | Keep as a short entry point |
| `remotion-engineering`, `motion-art-direction`, `artistique-sdk`, `motion-studio-workflow` | Archive |
| `component-intelligence`, `project-analysis`, `performance-optimization`, `token-efficiency`, `documentation-maintenance` | Not about video: take out of the MDE path |

## 7. Requirements for the v8 blueprint

1. A rule with a figure lives in a single place, in the linter; the skill explains it and points to it.
2. An error message never proposes a specific layout, it points back to the cognitive function.
3. Each rule is tested against v5 **and** v6: if v6 passes, the rule is bad.
4. No instruction without a real capability of the engine.
5. An anti-monotony rule is measured on the picture or the screen time, never on a name chosen by the agent.
