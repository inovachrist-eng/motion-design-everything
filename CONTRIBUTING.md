# Contributing to Motion Studio

## Local start (Windows)

```powershell
.\scripts\start-dev.ps1
```

Useful options: `-Only runtime`, `-Only portail`, `-DryRun`, `-Detach`.

## Checks required before every PR / commit

### Rust
```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Portal (`portail`)
```powershell
npm run lint
npm run typecheck
npm test
npm run build
```

### MCP server (`apps/mcp-server`)
```powershell
npm run typecheck
npm test
```

### Documentation drift
```powershell
node scripts/check-docs-drift.mjs --self-test
```

Any change to an API contract, a SQLite migration, an MCP tool or a Skill must come with an update of `README.md` / `docs/*.md` (checked automatically by `.github/workflows/pipeline.yml`).
