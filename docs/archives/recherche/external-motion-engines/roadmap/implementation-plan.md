# Implementation plan

```mermaid
flowchart LR
  P1["Phase 1: Research & ADR"] --> P2["Phase 2: llms.txt & skills/mde/"]
  P2 --> P3["Phase 3: physics.ts, contact-sheet.mjs, validate.ts, audio-tail, MCP"]
  P3 --> P4["Phase 4: Tests, visual contact sheet, docs & CI sync"]
```

## Detail of the phases
1. **Phase 1, Documentation & ADR**: sheets of the verified repositories (15 sections), comparison matrices, opportunities, architecture audit, ADR-001 & ADR-002.
2. **Phase 2, Modular AI ecosystem**: `llms.txt` (< 50 lines), `skills/mde/` (hub + 4 references + 5 sub-skills), update of `skills/registry.json`.
3. **Phase 3, P0/P1 upgrades**:
   - `packages/artistique/src/physics.ts` (`solveSpring`, `mixOklabHex`, `seededNoise`).
   - `scripts/contact-sheet.mjs` (FFmpeg contact sheet without Python).
   - Alert `TEXT_DENSITY_HIGH` (`> 4.5 words/s`) in `packages/artistique/src/validate.ts`.
   - Automatic alignment of the end of the audio in `scripts/render-artistique.mjs` (final non-beat concat branch).
   - MCP tool `build_contact_sheet` and resource `motion://llms.txt`.
4. **Phase 4, Verification & Synchronisation**:
   - Test suite `packages/artistique/src/external-innovations.test.ts`.
   - Generation & visual inspection of `entrainement/2/v6/contact-sheet.png`.
   - Update of `docs/SKILLS_SPECIFICATION.md` and `docs/MCP_SPECIFICATION.md`.
   - Complete Vitest validation (`--pool=forks --maxWorkers=1`) + `apps/mcp-server` typecheck/test.
