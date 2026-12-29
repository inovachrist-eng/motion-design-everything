# Contributing to Motion Studio

## Local start (Windows)

```powershell
cargo run -p ms-app --example ouvre -- --donnees tmp/essai
```

This opens the window with its data apart. The whole program, with its local server: `cargo run -p ms-runtime -- --data-dir tmp/essai`.

## Checks required before every PR / commit

### Rust
```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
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
