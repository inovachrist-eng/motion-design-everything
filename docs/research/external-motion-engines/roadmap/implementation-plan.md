# Plan d'implémentation

```mermaid
flowchart LR
  P1["Phase 1: Recherche & ADR"] --> P2["Phase 2: llms.txt & skills/mde/"]
  P2 --> P3["Phase 3: physics.ts, contact-sheet.mjs, validate.ts, audio-tail, MCP"]
  P3 --> P4["Phase 4: Tests, contact-sheet visuel, sync docs & CI"]
```

## Détail des phases
1. **Phase 1 — Documentation & ADR** : fiches des dépôts vérifiés (15 sections), matrices comparatives, opportunités, audit architecture, ADR-001 & ADR-002.
2. **Phase 2 — Écosystème IA modulaire** : `llms.txt` (< 50 lignes), `skills/mde/` (hub + 4 références + 5 sous-skills), mise à jour de `skills/registry.json`.
3. **Phase 3 — Upgrades P0/P1** :
   - `packages/artistique/src/physics.ts` (`solveSpring`, `mixOklabHex`, `seededNoise`).
   - `scripts/contact-sheet.mjs` (planche-contact FFmpeg sans Python).
   - Alerte `TEXT_DENSITY_HIGH` (`> 4.5 mots/s`) dans `packages/artistique/src/validate.ts`.
   - Alignement automatique de fin audio dans `scripts/render-artistique.mjs` (branche concat finale non-beat).
   - Outil MCP `build_contact_sheet` et ressource `motion://llms.txt`.
4. **Phase 4 — Vérification & Synchronisation** :
   - Suite de tests `packages/artistique/src/external-innovations.test.ts`.
   - Génération & inspection visuelle de `entrainement/2/v6/contact-sheet.png`.
   - Mise à jour de `docs/SKILLS_SPECIFICATION.md` et `docs/MCP_SPECIFICATION.md`.
   - Validation complète Vitest (`--pool=forks --maxWorkers=1`) + `apps/mcp-server` typecheck/test.
