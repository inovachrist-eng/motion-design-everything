# ADR-002: Modular skills `skills/mde/` and root `llms.txt`

- **Status**: Accepted
- **Date**: 2026-12-25

## Context
The 14 existing skills in `skills/` cover varied areas, but an incoming agent has neither an ultra-short entry point (`llms.txt`, `givemotion` pattern) nor a progressive hub split into `references/` + sub-skills (`hyperframes` pattern).

## Decision
1. Add a concise `llms.txt` file (< 50 lines) at the root of the repository and expose it through the MCP resource `motion://llms.txt`.
2. Add `skills/mde/SKILL.md`, 4 files in `skills/mde/references/`, and 5 thematic sub-skills (`composition`, `animation`, `vector-design`, `storytelling`, `quality-control`).
3. Register `mde` and the 5 sub-skills in `skills/registry.json` **without deleting or breaking the 14 existing entries**.

## Consequences
- **Positive**: LLM onboarding minimal in tokens, progressive routing by discipline, full compatibility with `apps/mcp-server/src/skills-loader.ts` and `docs/doc-map.json`.
- **Trade-off**: keep `docs/SKILLS_SPECIFICATION.md` in sync with the registry.
