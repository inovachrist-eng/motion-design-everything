# Marketing Videos: `sub-level/marketing-videos`

1. **General presentation**: `https://github.com/sub-level/marketing-videos`, `131★`, licence `MIT`, language `TypeScript`, last push verified `2026-10-07`. Marketing video creation pipeline driven by Claude Code and Remotion.
2. **Technical architecture**: Video production repository with ready-to-use MCP integration (`.mcp.json.example`) around Remotion.
3. **Technologies used**: TypeScript, Remotion, Claude Code, MCP.
4. **Main innovations**: MCP configuration reproducible as soon as it is cloned (`.mcp.json.example`), oriented towards a marketing pipeline.
5. **Features really implemented**:
   - Claude Code + Remotion pipeline.
   - `.mcp.json.example`.
6. **Strengths**: Easy to get started for an external agent through MCP.
7. **Weaknesses**: Narrow scope (Remotion marketing videos) compared with a multi-layout + 3D + documentary engine.
8. **Limits and technical problems**: Few reusable advanced composition primitives.
9. **Quality of the documentation**: Concise and practical.
10. **Quality of the tests**: Not audited in depth in this pass.
11. **Quality of the integration with AI agents**: Good (quick start with `.mcp.json.example`).
12. **Features reusable in MDE**: Inspiration to document the MCP connection properly in `llms.txt` and `skills/mde/references/layouts-and-mcp.md`.
13. **Difficulty of integration in MDE**: **Very low**.
14. **Risks and incompatibilities**: None.
15. **Recommendations**: Keep MDE's MCP server as the main entry point and make it immediately discoverable from `llms.txt`.
