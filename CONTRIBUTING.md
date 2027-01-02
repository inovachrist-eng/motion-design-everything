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

## Branches, commits & pull requests

### Conventional titles & commit messages
Every Pull Request title (and every squash commit on `main`) must follow:

```text
<type>[(<scope>)][!]: <short summary>
```

Allowed types:
- `feat`: new user-facing capability
- `fix`: bug fix
- `docs`: documentation only
- `chore`: maintenance, tooling, housekeeping
- `refactor`: internal restructuring without behavior change
- `test`: adding or updating tests
- `perf`: performance improvement
- `ci`: CI/CD workflow changes

`<scope>` is optional and uses lowercase characters, digits, `.`, `_`, `/`, or `-` (for example `feat(mcp): ...`, `fix(rendu): ...`, `ci(pr-title): ...`). Add `!` before `:` for breaking changes.

The workflow [`.github/workflows/pr-title.yml`](.github/workflows/pr-title.yml) enforces this pattern automatically:

```text
^(feat|fix|docs|chore|refactor|test|perf|ci)(\([a-z0-9._/-]+\))?!?: .+
```

### One PR, squash-merged
- Group related edits, fixes, and docs for a single topic into **one Pull Request**.
- Always fill out [`.github/pull_request_template.md`](.github/pull_request_template.md).
- Merge Pull Requests using **Squash and merge** (`gh pr merge --squash`) so `main` stays linear and readable.
- Never force-push or rewrite `main` history (tags and published releases sit on it).

See [`docs/fr/architecture/branches-et-commits.md`](docs/fr/architecture/branches-et-commits.md) for the remote branch audit and recent `main` history analysis.
