<p align="center">
  <strong>English</strong> · <a href="README.fr.md">Français</a> · <a href="docs/README.md">📚 Docs Hub</a>
</p>

<h1 align="center">🎬 Motion Design Everything (MDE)</h1>

<p align="center">
  <strong>You describe a video. Your AI writes it. MDE draws it, animates it and gives you the MP4.</strong><br>
  Free and open source for Windows &amp; Linux — runs locally on <code>127.0.0.1</code>.
</p>

<p align="center">
  <a href="https://github.com/inovachrist-eng/motion-design-everything/actions/workflows/pipeline.yml"><img src="https://github.com/inovachrist-eng/motion-design-everything/actions/workflows/pipeline.yml/badge.svg" alt="CI Pipeline"></a>
  <a href="https://github.com/inovachrist-eng/motion-design-everything/releases/latest"><img src="https://img.shields.io/badge/version-v0.7.7-blue" alt="Version"></a>
  <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Node.js-24-339933?logo=node.js&logoColor=white" alt="Node.js">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-lightgrey" alt="Platforms">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-green" alt="License"></a>
</p>

<p align="center">
  <a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/assets/visual-guide/previous-vs-current.mp4">
    <img src="docs/assets/visual-guide/previous-vs-current.webp" width="100%" alt="Previous Version vs Current Version: MDE v0.7.5 vs v0.7.6 Rust engine">
  </a>
</p>
<p align="center"><b><a href="docs/assets/visual-guide/previous-vs-current.mp4">▶ Watch Previous Version vs Current Version, with sound</a></b> (1 min, English)</p>

<p align="center">
  <a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/assets/visual-guide/caret.mp4">
    <img src="docs/assets/visual-guide/caret.webp" width="100%" alt="Caret: a blue text cursor types a line, becomes a 3D object, falls with 80 dominoes, turns into 200,000 points of light">
  </a>
</p>
<p align="center"><b><a href="docs/assets/visual-guide/caret.mp4">▶ Watch "Caret", with sound</a></b> (1 min, English)</p>

<p align="center">
  <a href="#-quick-start">Quick Start</a> ·
  <a href="#-architecture--measured-benchmarks">Architecture</a> ·
  <a href="#-the-mde-language-filmmdsl">MDSL</a> ·
  <a href="#-ai-workshop--mcp-server">MCP</a> ·
  <a href="#-repository-structure">Structure</a> ·
  <a href="#-documentation-en--fr">Docs</a> ·
  <a href="#-cicd--build-performance">CI/CD</a> ·
  <a href="#-contributing">Contribute</a>
</p>

---

## 🚀 Quick Start

| Step | What you do |
| --- | --- |
| **1. Download** | Grab the archive for your OS from the [latest release](https://github.com/inovachrist-eng/motion-design-everything/releases/latest) (`MotionStudio-windows-x64.zip` or `MotionStudio-linux-x64.zip`). |
| **2. Install** | **Windows:** run `MotionStudio-Installer.exe`. **Linux:** run `./MotionStudio`. Signed Ed25519 updates download only changed files. |
| **3. Connect your AI** | In **Modèles** (Models), pick Ollama / LM Studio, an API key, or a connected account. For Claude Code, Cursor, Gemini, or Windsurf, use **Réglages** → *Copy for Claude Code / another AI*. |
| **4. Create** | Describe your video (subject, length, facts). Your AI writes `film.mdsl`, previews frames, self-corrects, and renders the MP4. |

For contributors running from source (requires Rust, Node.js 24, FFmpeg):

```powershell
npm ci
cargo run -p ms-app --example ouvre -- --donnees tmp/essai
```

---

## 🏗️ Architecture & Measured Benchmarks

MDE moves hot rendering and audio paths from headless browser scripts to pure-Rust crates (`ms-2d`, `ms-audio`, `ms-scene`, `ms-mde-lang`) while keeping everything local on `127.0.0.1:4789`.

```text
You ──► Desktop window (ms-app, egui/wgpu) ──┐
                                              ├──► Local runtime (127.0.0.1:4789) ──► Render queue ──► MP4
AI  ──► MCP server (apps/mcp-server, TS)   ──┘
                 │
                 └── film.mdsl ──► ms-mde-lang ──► ms-2d / ms-scene / ms-audio
```

| Layer | Previous engine (`v0.7.5`) | Rust implementation (`v0.7.6+`) |
| --- | --- | --- |
| **2D & typography** | Headless Chromium + Playwright + Canvas2D | **`ms-2d`**: `vello_cpu 0.4` + `harfrust 0.15` (**0 Chromium** for native layers) |
| **Audio & FFT** | Multi-pass FFmpeg CLI | **`ms-audio`**: `symphonia 0.5` + `realfft 3.5` + `ebur128 0.1` (**0 C deps**, real 64-band FFT) |
| **Audio mastering** | 1-pass `loudnorm` | **`ms-audio` + `rubato 0.16`**: 4× oversampled brickwall true-peak limiter |
| **3D engine (`wgpu`)** | Static pivots, un-sorted glass | **`ms-scene`**: bevels, polygon holes, glass sorting, ACES Filmic, `P50/P95/P99` metrics |
| **Film language** | Verbose JSON | **`ms-mde-lang`**: English-only `film.mdsl`, zero external deps, line-accurate diagnostics |
| **Desktop IDE** | Fixed drawer | **`ms-app` (`egui`/`wgpu`)**: resizable AI sidebar, adaptive `Proxy/HD` preview, Ed25519 plugins |

### Measured Benchmarks (`Windows 11 · Intel i5-7300U 2c/4t · 8 GB RAM · --release`)

| Benchmark | Previous (`v0.7.5`) | Current Rust (`v0.7.6`) | Measured Gain |
| --- | ---: | ---: | --- |
| **600f `1920×1080 @ 60 fps` 2D MP4** | `134.0 s` (`224 ms/f`, Chromium) | **`11.95 s`** (`15.37 ms/f` avg) | **`11.2×` faster** (`-91.1%`) |
| **Pure 2D frame render (`--out rien`, 1080p)** | N/A | **`9.19 ms/f` avg** (`7.77 ms` P50) | **`108+ FPS`** CPU Rust |
| **60 s WAV analysis (LUFS + TP + hits)** | `669–1,170 ms` (FFmpeg CLI) | **`162.9 ms` internal** (`220 ms` wall) | **`3.0×–5.3×` faster** |
| **60 s real 64-band FFT (`1,800f @ 30 fps`)** | N/A | **`22.1 ms` internal** (`86.3 ms` wall) | Real-time reactivity |
| **All-cut 4×2s 720p30 concat** | `4,453 ms` (re-encode) | **`512 ms`** (`-c copy`) | **`8.7×` faster** |
| **Film source size (`Caret`, 1 min)** | `46,174` chars (JSON) | **`7,137` chars** (`film.mdsl`) | **`-85%`** characters |
| **4 optimized MCP tool payloads** | `40,126 B` | **`7,773 B`** | **`-80.6%`** payload |

<p align="center"><img src="docs/assets/visual-guide/lieux-3d.webp" width="100%" alt="Ten 3D places drawn by ms-scene"></p>

---

## 🎬 The MDE Language (`film.mdsl`)

```mdsl
mde 5
title "My first video"
direction { format 16:9, theme dark-luxe, fps 30, syncMode fixed, voiceSource silent, captions false, sfx false }

let orange = #ff4d12

scene balls "Three balls fall" 4s {
  narrationMode silent
  layer scene-3d {
    ground studio
    color #2b46f0
    view { position 0 1.6 7, lookAt 0 1.3 0 }
    for i in 0..3 {
      object sphere {
        material lacquer
        color $orange
        keyframe ($i * 0.5s) { position (($i - 1) * 1.5m) 5m 0 }
        keyframe ($i * 0.5s + 0.5s) { position (($i - 1) * 1.5m) 0 0, ease launch }
      }
    }
  }
}
```

Explore [example films](examples/), the [Caret JSON vs MDSL comparison](examples/caret/README.md), and the [VS Code extension](editors/vscode-mdsl/).

---

## 🤖 AI Workshop & MCP Server

MDE acts as a local **MCP server** ([`apps/mcp-server`](apps/mcp-server/)) connected to `127.0.0.1:4789`, letting Claude Code, Cursor, Codex, and Antigravity create projects, inspect frames (`project_preview`), analyze sound/rhythm, reuse Atelier assets, and render MP4s.

- Full MCP tool reference: [`docs/en/MCP_SPECIFICATION.md`](docs/en/MCP_SPECIFICATION.md)
- Skills & agent rules (single source of truth): [`.agents/`](.agents/) (with root stub [`CLAUDE.md`](CLAUDE.md))

---

## 📁 Repository Structure

```text
motion-design-everything/
├── .agents/              # Single source of truth for AI skills, rules, agents & hooks
├── .github/              # Unified CI Pipeline, Release, Benchmark & PR workflows
├── apps/
│   └── mcp-server/       # TypeScript MCP server (127.0.0.1:4789 bridge)
├── benchmarks/           # Unified suites, metrics, JSON vs MDSL & Carre benchmarks
├── crates/               # 18-crate Rust workspace (ms-app, ms-2d, ms-audio, ms-scene, ms-mde-lang…)
├── docs/
│   ├── en/               # Primary English documentation (+ BUILD_CI_AUDIT.md)
│   ├── fr/               # French documentation (+ AUDIT_BUILD_CI.md)
│   ├── assets/           # Shared diagrams, WebP previews & demo MP4s
│   ├── doc-map.json      # Code-to-doc drift verification map
│   └── README.md         # Bilingual docs hub
├── editors/
│   └── vscode-mdsl/      # VS Code syntax highlighting & snippets for .mdsl
├── entrainement/         # Local training log (HISTORIQUE.md tracked; renders gitignored)
├── examples/             # Example films (caret, losange-cube, visite-3d, scenarios…)
├── licenses/             # Third-party license notices
├── packages/             # 9 TypeScript workspace packages (engines, schemas, Atelier)
├── schemas/              # Active contracts (mcp-tools.txt, mdsl-words.txt, mde-v6.schema.json)
└── scripts/              # Render, packaging, versioning, verification & docs sync scripts
```

---

## 📚 Documentation (EN / FR)

| Need | English (`docs/en/`) | Français (`docs/fr/`) |
| --- | --- | --- |
| **Hub** | [English Index](docs/en/README.md) | [Index Français](docs/fr/README.md) |
| **User guide** | [How It Works](docs/en/HOW_IT_WORKS.md) | [Guide utilisateur](docs/fr/GUIDE_UTILISATEUR.md) |
| **Architecture** | [Overall Architecture](docs/en/ARCHITECTURE.md) | [Synthèse FR](docs/fr/ARCHITECTURE.md) |
| **3D Engine & Window** | [engine-3d.md](docs/en/architecture/engine-3d.md) · [rust-portal.md](docs/en/architecture/rust-portal.md) | — |
| **Signed Updates** | [updates.md](docs/en/architecture/updates.md) | — |
| **MDSL Language** | [film-mdsl.md](.agents/skills/mde/references/film-mdsl.md) | [mde-dsl.md](docs/fr/architecture/mde-dsl.md) · [artistique-rust.md](docs/fr/architecture/artistique-rust.md) |
| **MCP & Skills** | [MCP_SPECIFICATION.md](docs/en/MCP_SPECIFICATION.md) · [SKILLS_SPECIFICATION.md](docs/en/SKILLS_SPECIFICATION.md) | — |
| **Build & CI Audit** | **[BUILD_CI_AUDIT.md](docs/en/BUILD_CI_AUDIT.md)** | **[AUDIT_BUILD_CI.md](docs/fr/AUDIT_BUILD_CI.md)** |

---

## ⚙️ CI/CD & Build Performance

A single unified workflow — [`.github/workflows/pipeline.yml`](.github/workflows/pipeline.yml) (`Pipeline`) — runs fast checks across all branches and full packaging/E2E verification on `main`, pull requests, and manual dispatches:

```mermaid
flowchart LR
  C[changes filter] --> R[Rust Linux<br/>fmt+clippy+test] & RW[Rust Windows<br/>fenêtre · programme] & M[MCP] & V[Video engines] & D3[3D engine]
  D[depart<br/>version tests] --> F[Fabriquer<br/>Win & Linux]
  T[documentation] --> F
  R & RW & M & V & D3 --> F --> E[Essayer<br/>Win & Linux] --> A[Répéter release] --> B[Bilan]
  B -. on main .-> L[Release]
```

- **Optimizations applied (Wave A):** global `CARGO_INCREMENTAL: 0`, `Swatinem/rust-cache@v2` on all Cargo jobs, single Linux `cargo fmt`, parallel Windows Rust split (`fenêtre` / `programme`), decoupled `depart`, doc-only skip on non-`main` branches, 1-commit `HEAD~1` guard, `skipped`-tolerant `bilan`.
- **Publishing:** [`.github/workflows/release.yml`](.github/workflows/release.yml) publishes the already-verified zips from `main` without rebuilding.
- **Wave B Audit & Target Feedback Tiers *(design targets, not yet measured)*:** local targeted `5–15 s` · single module `30–90 s` · warm full CI `2–5 min` — see [`BUILD_CI_AUDIT.md`](docs/en/BUILD_CI_AUDIT.md).

---

## 🤝 Contributing

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a Pull Request. Local pre-PR checks:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run docs:check
node scripts/check-docs-drift.mjs --self-test
```

## 📄 License & Credits

Licensed under the [Apache 2.0 License](LICENSE). Third-party acknowledgements are in [CREDITS.md](CREDITS.md) and [`licenses/`](licenses/).
