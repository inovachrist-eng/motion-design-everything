# Performance & Hardware constraints

- **Local reference machine**: Intel Core i5-7300U (2C/4T), 7.9 GB RAM, Windows, Node v24.13.0, FFmpeg 9.1.
- **Decisions guided by these constraints**:
  - Vitest always run with `--pool=forks --maxWorkers=1`.
  - `scripts/contact-sheet.mjs` uses **pure FFmpeg** (zero Python, zero loading of a heavy Node graphics library).
  - `packages/artistique/src/physics.ts` is 100% pure TypeScript, zero dependencies, O(1) execution time.
  - Multi-subframe motion blur (`ft-motion`) deliberately **not enabled by default**.
  - `render-artistique.mjs` keeps the adaptive concurrency (`1 worker` if `<= 4 threads` or `<= 9 GB RAM`) and the `BELOW_NORMAL` priority.
