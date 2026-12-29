# Redesign of the MDE skill: phase 4, tidying up

Date: 2026-12-27.

| Subject | Before | Now |
| --- | --- | --- |
| Sound effects of the render | In the third-party skill `media-use` | `packages/mde-render/sfx`, with their credits |
| Finding Chrome | A Windows address copied into four scripts, a list in the v9 engine | A single function, `packages/mde-stage/src/node/chrome.ts` |
| Links in the documentation | 27 links to the `D:` disk | Relative; a test refuses the others |
| Detection of the skill | None | The guide itself in `.agents/skills/mde`, and a short pointer in `.claude/skills/mde` |
| Folder of the skills | `skills/` and `.agents/skills` | `.agents/skills` only |
| `llms.txt` and `docs/SKILLS_SPECIFICATION.md` | Described deleted skills | Rewritten |
| Skill loader of the MCP | Depended on the launch folder | Finds the repository by itself |

## Still open

- `media-use` is no longer used by the engine. Its removal was planned in phase 1; it awaits the author's agreement.
- Pixabay licence: use in a film is allowed, the redistribution of the sounds alone in a public repository remains to be checked.
