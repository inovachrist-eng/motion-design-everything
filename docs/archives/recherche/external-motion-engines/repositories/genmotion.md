# Genmotion: `Afnanksalal/genmotion`

1. **General presentation**: `https://github.com/Afnanksalal/genmotion`, `4★`, licence `MIT`, language `TypeScript`, last push verified `2026-09-10`. Declarative motion design engine built around a Creative IR.
2. **Technical architecture**: Typed intermediate representation (`docs/IR.md`), native Skia workers sending the frames to FFmpeg (`high` = 1920px CRF 14), MCP server (`src/mcp.ts`) and dedicated skill (`skills/genmotion/`).
3. **Technologies used**: TypeScript, Skia (native workers), FFmpeg, MCP.
4. **Main innovations**: Very clean Creative IR, typed tracks (numeric, perceptual colour, point, rect, discrete, shortest angle), timing by physical spring, measured SVG paths (trim/follow) and nested compositions with cycle detection.
5. **Features really implemented**:
   - Creative IR (`docs/IR.md`).
   - Explicit contracts (`CAPABILITY-CONTRACTS.md`) and media ledger (`MEDIA-LEDGER.md`).
   - Perceptual interpolation, physical springs, shared anchors and cycle rejection.
   - MCP server (`src/mcp.ts`) and skill `skills/genmotion/`.
6. **Strengths**: Remarkable engineering rigour for an engine programmable by AI: clear separation of data / time / render, OKLab interpolation and realistic physics.
7. **Weaknesses**: Low community adoption (`4★`), cost of integrating the native Skia workers.
8. **Limits and technical problems**: Switching MDE to Skia would imply a complete rewrite of the existing HTML/Tailwind/Shiki/Three.js render.
9. **Quality of the documentation**: Very high for the size of the repository (`docs/IR.md`, `CAPABILITY-CONTRACTS.md`, `MEDIA-LEDGER.md`).
10. **Quality of the tests**: Architecture designed around verifiable contracts.
11. **Quality of the integration with AI agents**: Very good (`src/mcp.ts` + `skills/genmotion/`).
12. **Features reusable in MDE**:
    - **Analytical spring solver (`solveSpring`)**.
    - **Perceptual OKLab colour interpolation (`mixOklabHex`)**.
    - **Seeded deterministic noise (`seededNoise`)**.
13. **Difficulty of integration in MDE**: **Low** for the mathematical primitives (`packages/artistique/src/physics.ts`); **High** for the Skia backend (rejected).
14. **Risks and incompatibilities**: Native Skia dependency incompatible with a light CI and with Windows without a precompiled binary.
15. **Recommendations**: Adopt the mathematics (spring, OKLab, seeded noise) and evolve MDE incrementally (**ADR-001**).
