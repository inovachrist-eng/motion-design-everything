# Contribuer à Motion Studio

## Démarrage local (Windows)

```powershell
.\start-dev.ps1
```

Options utiles : `-Only runtime`, `-Only dashboard`, `-DryRun`, `-Detach`.

## Vérifications obligatoires avant chaque PR / commit

### Rust
```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Dashboard (`apps/dashboard`)
```powershell
npm run lint
npm run typecheck
npm test
npm run build
```

### Serveur MCP (`apps/mcp-server`)
```powershell
npm run typecheck
npm test
```

### Dérive documentaire
```powershell
node scripts/check-docs-drift.mjs --self-test
```

Toute modification d'un contrat API, d'une migration SQLite, d'un outil MCP ou d'un Skill doit être accompagnée d'une mise à jour de `README.md` / `docs/*.md` (vérifiée automatiquement par `.github/workflows/docs-drift.yml`).
