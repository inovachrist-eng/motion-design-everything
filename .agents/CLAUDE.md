# Motion Studio (MDE)

Free software that makes videos with an AI: a Rust program with its window, an MCP server, a render engine and a 3D engine.
This file gives the starting context. The rules per folder are in `.agents/rules/` and load when those files are touched.

## Where to look

| Subject | Folder | Notes |
| --- | --- | --- |
| Program, icon near the clock, local server | `crates/ms-runtime`, `crates/ms-api` | `docs/en/ARCHITECTURE.md` |
| Films, render queue, atelier | `crates/ms-films` | `docs/en/architecture/vision.md` |
| 3D engine | `crates/ms-scene` | `docs/en/architecture/engine-3d.md` |
| Rendering a film | `scripts/render-artistique.mjs`, `packages/artistique` | `docs/en/architecture/engine-3d.md`, last part |
| Window | `crates/ms-app`, `crates/ms-style`, `crates/ms-agents` | `docs/en/architecture/rust-portal.md` |
| MCP server | `apps/mcp-server` | `docs/en/MCP_SPECIFICATION.md` |
| The person's requests, done or not | | `docs/en/architecture/plan-and-truth.md` |

Making a film: skill `mde`. Working on the software: skill `logiciel-motion-studio`.

## Rules that apply everywhere

- Answer the owner in French, short and simple. End with what is done, not done, or done differently.
- Say so before departing from a request, never after.
- The working PC is small: 2 cores, 8 GB. A single heavy task at a time: no compilation during a render.
- A speed or a memory figure is announced as measured. Otherwise, write "estimate".
- No speed-up costs quality. Compare the pictures side by side before keeping it.
- A test program is always launched with `--data-dir` pointing to a separate folder. Otherwise it opens the real database.
- Never search the whole disk. Change nothing in the frozen copy of the benchmark.
- No commit and no push without being asked.

## Checking

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run docs:check
```

The rest is in `CONTRIBUTING.md`. When an API contract, a table, an MCP tool or a skill changes, `docs/doc-map.json` says which page follows.
