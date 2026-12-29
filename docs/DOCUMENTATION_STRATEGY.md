# Documentation Strategy & Drift Detection: Motion Studio

## 1. Principle
The documentation is treated as a product artefact, versioned with the code. The machine file [doc-map.json](doc-map.json) links each area of the monorepo to the documents affected.

## 2. Levels of Documentation Drift
1. **No impact**: internal refactoring or CSS adjustment without a contract change.
2. **Possibly concerned**: added option or secondary behaviour.
3. **Probably out of date**: change of architecture, of flow or of CLI command.
4. **Update mandatory**: change to an MCP schema, an API endpoint, a SQLite migration or an installation prerequisite.

## 3. Automatic Checks (CI Phase 9)
- Validation of internal Markdown links.
- Check that the referenced paths exist.
- Comparison of the Git diff with `docs/doc-map.json` to produce a drift report on each PR.
- Check of version consistency (`Cargo.toml`, `package.json`, `.agents/skills/registry.json`).
