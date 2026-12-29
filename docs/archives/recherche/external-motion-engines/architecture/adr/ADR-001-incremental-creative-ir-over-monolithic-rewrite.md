# ADR-001: Incremental evolution of the Creative IR rather than a monolithic rewrite

- **Status**: Accepted
- **Date**: 2026-12-25

## Context
The external audit compares MDE v5 with very different native engines: `genmotion` (Skia workers + Creative IR) and `lumina` (GPU UI compositor in Rust). The temptation would be to rewrite the engine in Rust or Skia.

## Decision
**Keep the TypeScript/Node 24 + Chrome CDP + FFmpeg core** and evolve the `.mde.json` v5 format incrementally, importing only the high-value primitives (`physics.ts`, `contact-sheet.mjs`, `TEXT_DENSITY_HIGH`, audio-tail alignment).

## Consequences
- **Positive**: zero regression on Tailwind v4, Shiki, Playwright, Three.js, `simple-icons` and the GitHub Actions CI; maintenance cost under control on a 2C/4T CPU.
- **Trade-off**: the render stays bounded by the Chromium capture speed for heavy WebGL/DOM scenes, compensated by the SHA-256 cache and the `draft`/`preview`/`production` profiles.
