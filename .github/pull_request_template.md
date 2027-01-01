## What changed

<!-- Summarize the goal and key changes in a few bullet points. -->

## Type of change

- [ ] `feat` — new feature
- [ ] `fix` — bug fix
- [ ] `docs` — documentation only
- [ ] `chore` — maintenance / tooling
- [ ] `refactor` — internal restructuring (no behavior change)
- [ ] `test` — tests only
- [ ] `perf` — performance improvement
- [ ] `ci` — CI/CD workflow changes
- [ ] Breaking change (`!` in title)

## Verification checklist

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `npm run typecheck` and `npm test` (in `apps/mcp-server`, if touched)
- [ ] `node scripts/check-docs-drift.mjs --self-test` (if docs/contracts/skills touched)
- [ ] PR title follows `type(scope): summary` and will be merged with **Squash and merge**

## Not tested / Risks

<!-- List anything not verified locally, platform-specific caveats (Windows/Linux/macOS), or follow-up items. -->
