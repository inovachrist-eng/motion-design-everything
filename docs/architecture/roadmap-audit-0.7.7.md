# Audit & Transformation Roadmap (0.7.7+)

Tracks verified implementation status against the global Motion Studio audit. Nothing is marked done without passing code and tests; items not executed on Windows or not started yet are stated explicitly.

## 1. Completed Local Branches (ready for review & integration, NOT pushed)

| Branch | Head SHA | Scope | Verified |
| :--- | :--- | :--- | :--- |
| `fix/0.7.7-audit` | `029376a` | PR #22 audits + `--cle-publique` fail-closed + per-family MCP TTL (`fadeOutSec` kept because `scripts/render-artistique.mjs` reads it) | Node 5/5, Vitest 8/8, `docs_ok=true` |
| `fix/maj-certificats` | *(pending final commit)* | PR #23 certs/fallback/retry/resume hardening + `.reprise` early-failure fix + `place::patiente` + `genre_erreur` + `Canal::Stable/Beta` + HTTPS mirror (`MDE_UPDATE_URL`) + startup rollback helpers (`echange_avec_secours`, `valide_demarrage`, `restaure_si_echec`) | `fmt`, `ms-maj` tests green, `clippy` running, Windows real update **not tested** |
| `feat/compiler-reference` | `9f0f369` | `crates/ms-scene/tests/reference.rs` generator + `ref-mdsl.md`, `ref-scene-3d.md`, `ref-wgsl.md` + doc bug fixes (`hash3`, `fn shade`, `spin`, `serre`, `lettre`, `dissolve`) + CI drift gate | `fmt`, `clippy`, `reference`, `skills`, `docs_ok=true` |
| `fix/observability-flamegraph` | `b35e0a6` | Exclusive hierarchical `SpanTiming` stacks, `FoldedScope` (`app`/`system`/`all`) API + UI, structured `key=value` `log.txt` (`mesure:`), enriched `session.json` (`#[serde(default)]`), real `wgpu` GPU adapter reporting, 2 s live `RUNNING` flush + 4 cards | `fmt`, `ms-metrics` 12/12, `clippy` 5 crates, `docs_ok=true` |
| `chore/nettoyage-audit-077` | `2c0919c` | Clean extraction from PR #19 on 0.7.7: `invalid-color`, `no_json_film_blocks_in_skills`, read/`:stream`/`made_by_us` hardening, `AUDIT_0.5.1.md` archive, PR template, `pr-title.yml`, benchmark scripts, 18-crate `organisation.md` | `ms-mde-lang`, `ms-films` 5/5, `ms-agents` 9/9, `ms-app mains::tests` 4/4, `docs_ok=true` |
| `feat/p0-dx-audio-atelier` | *(pending commit)* | `tsc --noEmit` in `project_write`, `preview_audio`, `remux_audio` (`-c:v copy`), `atelier_search` `include_candidates` separation, 5 QA tools exposed directly in light mode | Vitest verification running |

### Integration order (when approved)
1. `fix/0.7.7-audit` (triggers `v0.7.7` release on `main` when pushed/merged)
2. `fix/maj-certificats` (resolve `CHANGELOG.md` + add `faute_auto: None` in `crates/ms-app/src/nouvelle.rs::tests::fenetre()`)
3. `feat/compiler-reference`
4. `fix/observability-flamegraph`
5. `chore/nettoyage-audit-077` (close stale PR #19)
6. `feat/p0-dx-audio-atelier`

## 2. Remaining Work (honest status)

### P0 — Reliability & Foundations
- **Real Windows 0.7.x → 0.7.8 self-update test**: **NOT TESTED** (requires two signed published releases on Windows, ideally behind AV/proxy TLS inspection).
- **Wire `echange_avec_secours` / `valide_demarrage` / `marque_tentative_ou_restaure` into `ms-colis` / `ms-runtime` startup** and expose `canal` / `source_url` controls end-to-end in `Reglages > Mises à jour`: **DONE** (PR #24 merged into `0.7.7` + `feat/p0-updater-rollback-mirror`).
- **Finish English-only cleanup without aliases** (`ATELIER_COMPONENT_ALIASES`, `ATELIER_PROP_ALIASES`, `GESTURE_VALUE_ALIASES`, WGSL French symbols): **NOT STARTED** (see `docs/plan-apres-0.7.7.md`).
- **Wire `ms-audio master` at end of render + post-AAC true-peak check**: **NOT STARTED**.

### P1 — UX & Editing Workspace
- **Full UI redesign & 15 editing components** (Composition Viewer, multitrack Timeline with filmstrips/waveforms, Keyframe/Graph Editor, Transform/Effect Controls, Shape/Mask Editor, Color Grading, Audio Mixer, Asset Browser, Text Animator, Particle System, Render Queue, accordion AI chat groups, direct Layer Inspector, global audio track): **NOT STARTED** (separate multi-PR Rust/`ms-app` initiative).

### P2 — Engine Capabilities
- **Pure-Rust 2D path bypassing Chromium (`ms-2d`)**: **PARTIAL** (`crates/ms-2d` exists since 0.7.6; zero-Chromium render path + benchmarks pending).
- **Declarative 2D primitives** (Bezier tracks, relative timeline, stagger, split text, SVG morph, text on path, parent/child groups): **NOT STARTED**.
- **True 2D/3D fusion & 3D quality** (shared Z-buffer/depth matte, glass refraction/IOR, contact AO/SSAO, soft shadows, ACES/AgX tone mapping, 3-axis `spin`, GPU instancing, frustum culling): **NOT STARTED**.
- **Velocity-buffer motion blur**: **NOT STARTED** (requires GPU/CPU timing benchmark against `chaos` scene baseline).

### P3 — Studio Ecosystem
- **Atelier visual cards & asset expansion** (multi-frame thumbnails, 15+ fonts, Brand Packs, WAV stems & curated CC0 SFX, 10–15 HDRIs, 15 PBR materials, GLB import, SVG extrusion): **PARTIAL** (`include_candidates` filtering implemented in `feat/p0-dx-audio-atelier`; asset packs & visual thumbnails pending).
- **Ed25519-signed plugin catalog**: **NOT STARTED**.

### P4 — Advanced Optimization
- **Whole-film SHA-256 render cache, `-c copy` unchanged scene groups, per-scene resume points, push completion notifications, GPU/VRAM utilization metrics**: **NOT STARTED**.
