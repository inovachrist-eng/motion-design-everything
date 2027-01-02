---
name: logiciel-motion-studio
description: Work on the code of the Motion Studio software (window, MCP, Rust crates, packages). Analyse an external project, reuse a component, measure an optimisation, keep the documentation right, read less. Also when asked in French to « travailler sur le code du logiciel », « analyser un projet externe » or « mesurer une optimisation ». Never to make a film (skill `mde`).
version: 1.0.0
---
# Working on Motion Studio

Answer in the language of the person.

**Read less.** `limit` on every `list_*` tool. Rely on `compact_summary` and the identifiers before opening a source. One skill at a time (`list_skills`, then `get_skill`).

**Analyse an external project.** `scan_external_project(project_id, local_path)`: framework, CSS colours, components. `tree_fingerprint` unchanged: do not start again. `list_projects` gives the summary.

**Reuse before creating.** `search_components` first. Similarity of 80% or more: shared component (`abstract`); 55 to 79%: adapter (`adapter`); less: keep separate (`keep_separate`). `createBrandAdapter` keeps the identity of each project.

**Optimise with a proof.** Measure before (`get_system_metrics`, `list_renders`, `node scripts/bench-3d.mjs` for 3D), change one thing, measure after. The SHA-256 cache avoids redoing unchanged scenes. Nothing risky without a test and a way back.

**Keep the documentation right.** An API contract, a SQLite schema, an MCP tool or a skill changes: `docs/doc-map.json` says which page follows, in the same commit. Check with `node scripts/check-docs-drift.mjs --self-test`.

**Never touch the data of the person.** Any test program is started with `--data-dir` pointing to a separate folder, even to read its help: without it, it opens the real database and migrates it.

**Resume without losing.** A long mission keeps its state in a file of `docs/en/architecture/` or `docs/fr/architecture/`: done and checked, next action, decisions. Not tested is written "not tested".
