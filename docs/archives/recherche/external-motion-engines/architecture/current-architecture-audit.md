# Audit of the current MDE architecture (v5)

## Strengths to preserve absolutely
- **3-file dependency injection**: `vision.mde.json` + `tokens.mde.json` + `storyboard.mde.json` resolved by `packages/artistique/src/resolver.ts`.
- **Dynamic registry `LayoutRegistry`** (`layout-registry.ts`) covering the families `editorial-2d`, `cinema-media`, `spatial-3d`, `code-terminal`, `data-viz` and `web-capture`.
- **Blocking validator `validateMdeStrict`** (`validate.ts`): blocks duplicate titles/voices, meta-prompt leaks, colours outside the tokens, orphan imports and scenes > 6s without `cues`.
- **Adaptive & deterministic render** (`scripts/render-artistique.mjs`): `window.seekTo(t)`, adaptive hardware concurrency (1 worker ≤4 threads / ≤9GB RAM), `BELOW_NORMAL` priority, SHA-256 cache + LRU purge, offline Shiki and icon library `simple-icons`/`lucide`.
- **Complete MCP server** (`apps/mcp-server/src/index.ts`): discovery (`discover_layouts`, `discover_components`), transactional patches (`apply_patch`, `rollback_mde_revision`), DOM and FFprobe QA.

## Gaps identified (addressed in this iteration)
1. **No root `llms.txt` and no modular skill hub**: the 14 skills in `skills/` are flat and do not yet follow the progressive routing `skills/mde/SKILL.md` + `references/` + sub-skills.
2. **No automated contact sheet**: `render-artistique.mjs --preview-only` generates the individual PNGs, but not a single grid that can be inspected at a glance.
3. **No reusable physical/perceptual primitives**: no `solveSpring`, `mixOklabHex` or `seededNoise` centralised in `@motion-studio/artistique`.
4. **No text density alert**: `validateMdeStrict` checks the cues on scenes > 6s but does not report an overload of text (`> 4.5 words/s`).
5. **Final non-beat concat branch in `render-artistique.mjs`**: the final concatenation without background music does not yet force the explicit alignment of the end of the audio (`apad=whole_dur` + `-t` based on the probed video duration).
