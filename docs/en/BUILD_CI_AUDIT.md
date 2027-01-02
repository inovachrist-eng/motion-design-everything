# Build & CI/CD Comparative Audit — Cargo vs Bazel (Wave B)

> **Scope & Honesty Rule:** This document clearly separates **(1) Real MDE measurements**, **(2) Documented external studies**, **(3) Commercial benchmarks**, **(4) Overlapping potential gain ranges (DO NOT SUM)**, and **(5) Unmeasured design targets**.

---

## 1. Two Distinct Problems to Measure Separately

1. **Real compilation time:** CPU/GPU/IO work required to build Rust crates, TS packages, and release packages.
2. **Multi-agent wait time:** Wall-clock time while AI coding agents (`Claude Code`, `Codex`, `Antigravity`) wait for GitHub Actions to validate concurrent changes.

---

## 2. Real MDE CI Measurements (`gh run view`)

Measured directly from GitHub Actions runs on `inovachrist-eng/motion-design-everything`:

### `Pipeline` on `main` (Run `#53242122188`, `push`, 2027-01-02)
- **Wall-clock duration:** `2,316 s` (**38 min 36 s**)
- **Cumulative runner time:** `3,954 s` (`65 min 54 s`)
- **Setup / teardown overhead:** `488 s` (**12.3%** overall, but **78.4%** in `mcp`, **61.5%** in `documentation`, **46.9%** in `moteurs`)

| Job | Runner | Total | Setup | Setup % | Primary Bottleneck |
| :--- | :--- | ---: | ---: | ---: | :--- |
| `Départ` | `ubuntu-latest` | 7 s | 4 s | 57.1% | Checkout + setup |
| `Contrôler · documentation` | `ubuntu-latest` | 13 s | 8 s | **61.5%** | Checkout + node setup |
| `Contrôler · outils de l'IA` (`mcp`) | `ubuntu-latest` | 51 s | 40 s | **78.4%** | `apt-get install ffmpeg` (15 s) + `rust-toolchain` (10 s) + `npm ci` (6 s) |
| `Contrôler · moteur 3D` | `ubuntu-latest` | 151 s | 37 s | 24.5% | `cargo build --release -p ms-scene` (86 s) |
| `Contrôler · moteurs vidéo` | `windows-latest` | 192 s | 90 s | **46.9%** | `choco install ffmpeg` (24 s) + `rust-toolchain` (23 s) + `npm ci` (21 s) + `vitest` (88 s) |
| `Contrôler · programme Rust · Linux` | `ubuntu-22.04` | 193 s | 22 s | 11.4% | `cargo test --workspace` (87 s) + `clippy` (59 s) |
| `Contrôler · programme Rust · Windows` | `windows-latest` | **506 s** | 100 s | 19.8% | Unsplit serial `clippy` (155 s) + `test` (194 s) + `reference` (53 s) |
| `Fabriquer · windows-x64` | `windows-latest` | **959 s** | 94 s | 9.8% | `cargo build --release` (408 s) + `manifeste` zstd-19 (324 s) + `Paquet` (129 s) |
| **`Fabriquer · linux-x64`** | `ubuntu-22.04` | **`1,610 s`** | 45 s | 2.8% | **`manifeste` zstd-19 (`1,082 s` / 18 min 02 s!)** + `cargo build --release` (415 s) |
| `Essayer · windows-x64` | `windows-latest` | 146 s | 21 s | 14.4% | E2E render test (80 s) |
| `Essayer · linux-x64` | `ubuntu-22.04` | 93 s | 8 s | 8.6% | E2E render test (43 s) |
| `Répéter la release` | `ubuntu-latest` | 30 s | 19 s | **63.3%** | Artifact download (15 s) |

> **Key Wave B Discovery:** In `Fabriquer · linux-x64`, `target/release/manifeste` (`crates/ms-maj/src/bin/manifeste.rs:12`) defaults to **zstd compression level 19**, consuming **`1,082 s` (18 min 02 s)** — **67% of the entire Linux build job** and **46.7% of total `Pipeline` wall-clock time**! Lowering `--niveau` (e.g., 3–9) should be benchmarked immediately in Wave B for pack size vs CI time.

### `Rapide` on `0.7.7` (Run `#53237063809`, `push`, 2027-01-02)
- **Wall-clock duration:** `194 s` (**3 min 14 s**)
- **Cumulative runner time:** `552 s`
- **Setup / teardown overhead:** **`268 s` (48.6%!)** — almost half of all runner time was pure setup before doing real work.
- Windows Rust split worked well: `fenêtre` (`106 s`) and `programme` (`176 s`) ran in parallel instead of `506 s` serial in `Pipeline`.

---

## 3. Documented External Studies & Commercial Benchmarks

- **arXiv study on 383 Bazel projects:** For long-building projects, median parallel speedups measured at **2×, 3.84×, 7.36×, and 12.8×**, and **4.22×–4.71×** median speedup for incremental builds. *(External academic study; depends heavily on graph fan-out and cache locality.)*
- **Reptilehaus 2026 study (141 CI jobs across 12 popular JS/TS projects):** **25.4%** of runner time spent on setup/teardown, **42 s** median setup time, **43.5%** of time on jobs under 2 minutes, and **18%** of jobs spent more time setting up than working. *(Directly mirrors MDE's measured **48.6%** setup in `Rapide` and **78.4%** in `mcp`.)*
- **Bitrise benchmark (September 2026):** Reports **5× to >140×** faster warm-cache vs cold-cache builds, and up to **90%** reduction with cache + upgraded runners. *(Commercial benchmark: interpret with caution.)*

---

## 4. Overlapping Potential Optimization Rankings (DO NOT SUM)

### Top 10 Global Build Optimizations (potential ranges, overlapping)
| Rank | Technique | Potential Wait-Time Reduction |
| ---: | :--- | :--- |
| 1 | Remote compilation cache | 40–90% |
| 2 | Distributed Remote Execution | 50–90% |
| 3 | Incremental / targeted builds | 30–85% |
| 4 | Dependency caching | 10–40% |
| 5 | Parallelized & selected tests | 30–80% |
| 6 | Stronger runners | 15–50% |
| 7 | Fast linker (`mold` / `lld`) | 5–30% |
| 8 | Dependency reduction | 5–30% |
| 9 | Cancelling obsolete CI runs | 0–30% wasted time avoided |
| 10 | Checkout & setup optimization | 5–25% |

### Top 10 GitHub Actions Optimizations (sizing targets, non-additive)
| Rank | Optimization | Potential CI Wait-Time Reduction |
| ---: | :--- | :--- |
| 1 | Remote build cache | 25–90% |
| 2 | Remote execution / distributed runners | 30–80% |
| 3 | Persistent compilation cache | 25–75% |
| 4 | Test parallelization | 20–70% |
| 5 | Stronger runners | 15–50% |
| 6 | Targeted module builds | 20–60% |
| 7 | Cancellation of superseded runs | 10–40% wasted time avoided |
| 8 | Dependency cache | 10–30% |
| 9 | Optimized checkout | 2–15% |
| 10 | Setup reduction | 5–25% |

---

## 5. Wave A Fixes Already Applied (`.github/workflows/pipeline.yml`)

- Unified `pipeline.yml` + `rapide.yml` (removed `rapide.yml`, kept `name: Pipeline` for `release.yml` compatibility).
- Added global `CARGO_INCREMENTAL: 0`.
- Added `Swatinem/rust-cache@v2` to ALL Cargo jobs (`rust`, `rust-windows`, `mcp`, `moteurs`, `moteur-3d`, `fabriquer`) with isolated keys/shared-keys to avoid mutual eviction.
- Ran `cargo fmt --all -- --check` once on Linux instead of duplicating on Windows.
- Removed serial `needs: depart` bottleneck from control jobs so checks launch at `t=0`.
- Preserved Windows 2-way Rust split (`fenêtre` / `programme`) with `clippy` coverage on both slices.
- Grouped `next-version.test.mjs` + `signe-manifeste.test.mjs` in `depart`.
- Added doc-only path filtering (`changes` job) on non-`main` branches/PRs while guaranteeing `fabriquer`/`essayer`/`repetition` always run on `main` pushes (`release.yml` safe).
- Added 1-commit `HEAD~1` guard for `check-docs-drift.mjs` (safe on orphan commit `Initial release - MDE`).
- Allowed `skipped` alongside `success` in `bilan`.

---

## 6. Real MDE Module Graph (18 Rust Crates + 10 TS Workspaces)

### Rust Crates (`Cargo.toml`)
| Crate | `.rs` | `.wgsl` | Ext Deps | Internal `ms-*` Deps |
| :--- | ---: | ---: | ---: | :--- |
| `ms-core` | 5 | 0 | 0 | — |
| `ms-mde-core` | 5 | 0 | 3 | — |
| `ms-mde-lang` | 23 | 0 | **0** | — |
| `ms-audio` | 5 | 0 | 7 | — |
| `ms-2d` | 5 | 0 | 8 | — |
| `ms-maj` | 14 | 0 | 5 | — |
| `ms-analyzer` | 1 | 0 | 0 | `ms-core` |
| `ms-db` | 5 | 0 | 0 | `ms-core` |
| `ms-metrics` | 5 | 0 | 0 | `ms-core` |
| `ms-style` | 6 | 0 | 3 | `ms-core` |
| `ms-agents` | 15 | 0 | 6 | `ms-core` |
| `ms-worker-host` | 2 | 0 | 0 | `ms-core`, `ms-db` |
| `ms-films` | 20 | 0 | 2 | `ms-core`, `ms-db`, `ms-mde-lang` |
| `ms-colis` | 12 | 0 | 10 | `ms-core`, `ms-maj`, `ms-style` |
| `ms-scene` | 21 | **8** | 8 | `ms-2d`, `ms-mde-lang` |
| `ms-api` | 7 | 0 | 0 | `ms-analyzer`, `ms-core`, `ms-db`, `ms-films`, `ms-mde-lang`, `ms-metrics`, `ms-worker-host` |
| `ms-app` | 43 | 0 | 5 | `ms-agents`, `ms-core`, `ms-db`, `ms-films`, `ms-maj`, `ms-metrics`, `ms-style`, `ms-worker-host` |
| `ms-runtime` | 5 | 0 | 2 | `ms-app`, `ms-api`, `ms-core`, `ms-db`, `ms-films`, `ms-maj`, `ms-metrics`, `ms-worker-host` |

### JS/TS Workspaces (`package.json`)
`apps/mcp-server` + `packages/`: `artistique`, `component-registry`, `mde-core`, `mde-native`, `mde-qa`, `mde-render`, `mde-stage`, `mde-web`, `shared-schemas`.

### Native & External Toolchain Dependencies
FFmpeg/FFprobe (CLI pipe/mux), WGSL shaders (`crates/ms-scene`, 8 files), `wgpu` + Mesa Vulkan (`ubuntu` headless CI), `libxkbcommon-x11-0`, SQLite (`sqlx`), Playwright/Chromium (optional fallback for legacy `.tsx` Atelier components), optional Blender (not currently linked in Cargo).

---

## 7. Cargo vs Bazel Evaluation & Top 3 Prototype Candidates

| Criterion | Cargo | Bazel |
| :--- | :--- | :--- |
| Rust dependency management | Excellent | Requires `rules_rust` / `crate_universe` |
| Rust compilation | Native | Via rules |
| Incremental builds | Yes | Yes |
| Local cache | Yes | Yes |
| Shared remote cache | External (`sccache`, etc.) | Built-in |
| Distributed compilation | Not native | Native (Remote Execution) |
| Multi-language orchestration | Limited | Very strong |
| Initial complexity | Low | High |

**Bazel's 4 pillars:** Dependency Graph, Remote Execution, Remote Cache, Parallel Build.

**Top 3 isolated Bazel prototype candidates (separate branch ONLY — never migrate `main`):**
1. **`ms-mde-lang`** (0 external deps, 23 `.rs` files) — validates pure-Rust compilation, unit tests, and hermetic action caching.
2. **`ms-audio`** (7 pure-Rust crates, 0 C deps) — validates external crate resolution via `crate_universe`.
3. **`ms-2d`** (8 pure-Rust crates) — validates heavier CPU graphics dependencies and incremental rebuilds.
*(Follow-up candidate: `ms-scene` to validate 8 WGSL shaders + multi-crate graph invalidation.)*

---

## 8. Alternatives & Complements to GitHub Actions

- **`sccache`**: Low-risk first step for Cargo remote caching (S3/R2/GCS/GHA backend) across Linux & Windows runners.
- **`mold` (Linux) / `lld` (Windows)**: Reduces link phase for large binaries (`MotionStudio`, `ms-scene`, test harnesses).
- **Blacksmith**: Faster runners + managed caching for GitHub Actions (drop-in upgrade without migrating build tool).
- **BuildBuddy**: Open-source Bazel platform (Build Event Viewer, Remote Cache, Remote Build Execution, observability).
- **Depot**: Accelerated cloud build infrastructure (Docker & GitHub Actions runners).
- **Buildkite**: CI orchestrator with self-hosted or cloud build agents.

---

## 9. Target Architecture: `MDE Build Orchestrator`

```text
AI Agents (Claude Code · Codex · Antigravity)
                    │
                    ▼
        MDE Build Orchestrator
  (Diff detection · Dependency graph · Scheduling)
            │                       │
            ▼                       ▼
       Local build             Remote build
   (Immediate feedback)       (Cloud workers)
            └──────────┬────────────┘
                       ▼
             Shared Remote Cache
       (Reusable compiled artifacts)
                       │
                       ▼
              CI GitHub Actions
   (Orchestrator: tests · security · integration · releases)
```

---

## 10. 7-Step Priority Roadmap & Design Targets

**Strategy:** Cargo + `sccache` + `manifeste` zstd-level tuning FIRST; Bazel + BuildBuddy ONLY if fair benchmarks prove a net win.

1. Measure every CI step continuously (baseline established above).
2. Verify Wave A Cargo/Rust cache hit rates after merge.
3. Add targeted module builds/tests mapped by changed crate/package paths (and benchmark `manifeste --niveau` 3–9 vs 19).
4. Test `sccache` + `mold` (Linux) / `lld` (Windows) and prune heavy dependencies.
5. Build an isolated Bazel prototype on a separate branch (`ms-mde-lang`, `ms-audio`, `ms-2d`).
6. Evaluate BuildBuddy / Remote Execution / Blacksmith / Depot / Buildkite costs vs latency (Windows + Linux).
7. Run a fair head-to-head benchmark (**Cargo optimized vs Bazel vs current GitHub Actions**) on identical modules, machines, and cache states (cold, warm, single-module edit).

### Design Targets (unmeasured objectives, NOT guarantees)
| Tier | Target | Scope |
| :--- | :--- | :--- |
| Targeted local feedback | `5–15 s` | Simple edit |
| Single-module validation | `30–90 s` | Targeted compile & tests |
| Full CI | `2–5 min` | Global validation with warm cache |
| Release build | Engine-dependent | Full optimization & packaging |
