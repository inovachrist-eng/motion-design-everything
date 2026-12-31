**English** · [Français](README.fr.md)

# Motion Design Everything (MDE)

**You describe a video. Your AI writes it. MDE draws it, animates it and gives you the MP4.**

Free and open source, for Windows and Linux. Everything runs on your computer, on `127.0.0.1`.

<p align="center"><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/previous-vs-current.mp4"><img src="docs/guide-visuel/previous-vs-current.webp" width="100%" alt="Previous Version vs Current Version: 1-minute English presentation comparing MDE v0.7.5 against the v0.7.6 Rust engine"></a></p>

<p align="center"><b><a href="docs/guide-visuel/previous-vs-current.mp4">▶ Watch Previous Version vs Current Version, with sound</a></b> (1 minute, English)</p>

<p align="center"><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/caret.mp4"><img src="docs/guide-visuel/caret.webp" width="100%" alt="Caret: a blue text cursor types a line, becomes a 3D object, falls with eighty dominoes, turns into 200,000 points of light and travels through eight places"></a></p>

<p align="center"><b><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/caret.mp4">▶ Watch "Caret", with sound</a></b> (1 minute)</p>

<p align="center">
  <a href="#why-mde-previous-engine-vs-rust-implementation">Why MDE</a> ·
  <a href="#get-started-in-four-steps">Get started</a> ·
  <a href="#the-mde-language-filmmdsl">The MDE language</a> ·
  <a href="#a-workshop-for-the-ai-you-choose">Your AI</a> ·
  <a href="#mde-is-also-an-mcp-server">MCP</a> ·
  <a href="#working-on-mde">Contribute</a> ·
  <a href="#documentation">Docs</a>
</p>

## Why MDE: Previous Engine vs Rust Implementation

MDE is built to run fast on everyday hardware without cloud render farms. Moving the hot paths from browser/CLI scripts to pure-Rust crates (`ms-2d`, `ms-audio`, `ms-scene`, `ms-mde-lang`) cuts render time, memory usage, and AI token overhead while keeping every check local on `127.0.0.1`.

### Architecture: Previous Engine (`v0.7.5`) vs Rust Implementation (`v0.7.6`)

| Layer | Previous engine (`v0.7.5`) | Rust implementation (`v0.7.6`) |
| --- | --- | --- |
| **2D & typography** | Headless Chromium + Playwright + React/Canvas2D + PNG readback | **`ms-2d`**: `vello_cpu 0.4` + `kurbo` + `peniko` + `harfrust 0.15` (raw RGBA stream, **0 Chromium** for native `text`/`shape`/`mask` layers) |
| **Audio analysis & FFT** | Multi-pass FFmpeg CLI + offline simulated wave bars | **`ms-audio`**: `symphonia 0.5` + `realfft 3.5` + `ebur128 0.1` (**0 C deps**, real 64-band FFT exposed via `analyze_fft` and WGSL `audio_fft(bin)`) |
| **Audio mastering** | 1-pass `loudnorm` (clipped hot mixes hit `+4.1 dBTP` / crashed when `measured_I > 0`) | **`ms-audio` + `rubato 0.16`**: 4× oversampled brickwall true-peak limiter (`48 → 192 → 48 kHz`) + exponential fade-out |
| **3D engine (`wgpu`)** | Static pivots on `grounded false`, un-sorted glass, no per-frame percentiles | **`ms-scene`**: `anchor center`, `pivot`, `boite` bevels, `polygon` `plane xy` + `holes`, GLB glass sorting, HDR shoulder roll-off + ACES Filmic, `<output>.metrics.json` (`P50/P95/P99`) |
| **Film language** | JSON specs (verbose, hard for AIs to edit cleanly) | **`ms-mde-lang`**: English-only `film.mdsl`, `default object`, `b`/`beat` units, `shape ./shader.wgsl`, bilingual line-accurate diagnostics |
| **Desktop IDE** | Fixed drawer, detached bottom bar, flat dark layers | **`ms-app` (`egui`/`wgpu`)**: resizable left AI sidebar, monotonic dark-mode elevation (`#141416 → #32323b`), adaptive `Proxy/HD` preview, SHA-256 plugin catalog |

### Measured Benchmarks (`Windows 11 · Intel i5-7300U 2c/4t · 8 GB RAM · --release`)

| Benchmark | Previous (`v0.7.5`) | Current Rust (`v0.7.6`) | Measured gain |
| --- | ---: | ---: | --- |
| **600f `1920×1080 @ 60 fps` 2D MP4** | `134.0 s` (`224 ms/f`, Chromium) | **`11.95 s`** (`15.37 ms/f` avg, `14.86` P50) | **`11.2×` faster** (`-91.1 %`, `0` Chromium) |
| **Pure 2D frame render (`--out rien`, 1080p)** | N/A | **`9.19 ms/f` avg** (`7.77 ms` P50) | **`108+ FPS`** pure CPU Rust |
| **60 s WAV audio analysis (LUFS + TP + hits)** | `669–1,170 ms` (FFmpeg CLI) | **`162.9 ms` internal** (`220 ms` wall) | **`3.0×–5.3×` faster** |
| **60 s real 64-band FFT (`1,800 f @ 30 fps`)** | Not available | **`22.1 ms` internal** (`86.3 ms` wall) | Real-time WGSL/2D reactivity |
| **Hot clipped audio → AAC 192k MP4** | `+4.1 dBTP` / `loudnorm` crash | **`-16.13 LUFS / -16.74 dBTP`** | `0` crash, `0` end-cut warning |
| **All-cut 4×2s 720p30 concat** | `4,453 ms` (re-encode) | **`512 ms`** (`-c copy` demuxer) | **`8.7×` faster** (`-88.9 %` RAM) |
| **Film source size (`Caret`, 1 min)** | `46,174` chars (JSON) | **`7,137` chars** (`film.mdsl`) | **`-85 %`** fewer characters |
| **MCP 4 optimized tool payloads** | `40,126 B` | **`7,773 B`** | **`-80.6 %`** (dedup + batch + compact) |

> [!NOTE]
> The 26 existing `.tsx` Atelier components stay supported alongside native `ms-2d` layers. Video H.264/AAC muxing keeps `ffmpeg.exe` via raw pipe / `-c copy` when LLVM/`clang` and FFmpeg C dev headers (`ffmpeg-next`) are absent on the machine.

## What MDE does

```text
Your idea ──► your AI writes film.mdsl ──► MDE checks it and shows it pictures ──► the AI corrects ──► MP4
```

- **A real studio, not a template.** Typography, drawing, 3D scenes with materials and lights, real videos, music, voices and captions, in one film.
- **Your AI, your choice.** Claude Code, Cursor, a model on your PC with Ollama or LM Studio, a key or an account you already have.
- **The AI sees its work.** After each change, MDE checks the film and sends the AI pictures of it. The AI corrects what is wrong before you see it.
- **Its own window.** Written in Rust and drawn by your graphics card, it shows your films, plays them, edits them and talks with your AI. No browser is needed.
- **Made for small computers.** One render at a time, and a short list of tools for the AI: from 51,747 to 18,665 characters (measured).

**"Caret"**, the video above, was made by an AI with MDE, in English, with the [MDE language](#the-mde-language-filmmdsl). A single text cursor crosses it, and each sentence shows one thing MDE can do:

| Sentence in the video | What you see |
| --- | --- |
| Write one line. It becomes a thing. | One line of text, then the 3D object it describes |
| Say it once. Get eighty. | A loop of the language: eighty dominoes from one |
| Or two hundred thousand. | Points of light, moved by a few lines of code |
| Wake a still picture. | A painting cut out by `study_picture`, then set in motion |
| Miss a letter? It says where. | The error, its line and its correction |
| 85% less to write. | The same film: 7,137 characters instead of 46,174 (measured) |
| Take it anywhere. | The same object in eight 3D places |

Another one, in French: [Le point sur les i](https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/le-point-sur-les-i.mp4) ("Dotting the i's", 1 minute).

<p align="center"><img src="docs/guide-visuel/lieux-3d.webp" width="100%" alt="Ten places drawn by MDE's 3D engine: desert, temple, pyramids, statue, city, mountains, sea, studio, village and forest"></p>

## Get started in four steps

| Step | What you do |
| --- | --- |
| **1. Download** | The zip for your system from the [latest release](https://github.com/inovachrist-eng/motion-design-everything/releases/latest): about 170 MB for Windows, 210 MB for Linux |
| **2. Install** | Windows: launch `MotionStudio-Installer.exe`. Linux: `./MotionStudio`. The window opens. From then on it offers new versions by itself and downloads only the files that changed |
| **3. Connect your AI** | On the **Modèles** (Models) page: an account, a key or a model of your PC. For Claude Code, Cursor, Gemini or Windsurf: **Réglages** (Settings), "Copy for Claude Code" or "Copy for another AI" |
| **4. Ask** | Write your idea in the bar at the bottom, with the subject, the length and the facts. Or press **Monter une vidéo de moi** (Edit a video of me) |

> [!NOTE]
> Windows may show "Windows protected your PC": the program is not signed yet. At the first launch, MDE downloads the browser that draws the films (130 MB, only once).

The whole tour, in pictures and without code: [How it works](docs/COMMENT_CA_MARCHE.md).

## The MDE language: `film.mdsl`

A film is a short text, `film.mdsl`, and nothing else: JSON is no longer accepted. MDE compiles it for its engines. This one drops three orange balls one after the other, under a title:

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
  layer ./titre.tsx { from 0.8s, texte Hello }
}
```

These 23 lines replace 92 lines of JSON. On a whole film the gap widens: "Caret", one minute long, takes 161 lines instead of 2,989. [The same film written both ways, and why we changed](examples/caret/README.md).

What the language brings:

| | |
| --- | --- |
| **Short to write** | No quotes around words, no commas between lines. The words of the language are English (`scene`, `layer`, `object`, `for`); the settings keep their name |
| **Say it once** | `let`, `template` and `include`, `for` loops, `if`, `default scene`, `import ./common.mdsl` |
| **Units and calculations** | `600ms`, `2min`, `20cm`, `90deg`, and `($i * 0.5s)` computed before the render. A unit that does not fit the setting is reported |
| **Clear errors** | The line, the column, what is wrong and how to fix it, in French or in English (`--lang en`). A key written twice is an error |
| **Code inside** | Components (`./titre.tsx`), HTML, CSS and WGSL shaders, by path or between backquotes, kept exactly |
| **Safe for AIs** | Typed parameters (`size: number 40..200`), components described with `extern`, a warning for every name never read, `match`, `..$base`, and `mde-lang explain` for every error |
| **Your promises** | `film.promises.mdsl` holds what you asked for (`max-duration 60s`, `format 9:16`). Every film is checked against it, and the AI cannot change it |
| **One source** | `film.mdsl` is what you, the AI and the window all write. `film.json` is an internal file the program makes from it: nobody writes it, and a film left in JSON is refused with a clear message |

```powershell
cargo run -p ms-mde-lang --bin mde-lang -- check film.mdsl
cargo run -p ms-mde-lang --bin mde-lang -- explain prop-inconnue
```

You rarely run these yourself: a new project already has its `film.mdsl`, the AI and the window write in it, and MDE compiles it each time the film is saved or previewed. Learn more: [the language, as the AI learns it](.agents/skills/mde/references/film-mdsl.md), and [why and how it was made](docs/architecture/mde-dsl.md) (in French). To write it by hand, [the VS Code extension](editors/vscode-mdsl) colours it and completes it.

## A workshop for the AI you choose

MDE works for video the way a coding agent works for code: the AI reads your film, changes it, checks it and tells you each step.

| You choose | What it does |
| --- | --- |
| **The AI, and its exact model** | On your PC with Ollama or LM Studio, with a key, or with an account you already have such as Antigravity. The model you pick is the one that answers |
| **Skills** | Methods in a folder with a `SKILL.md`. The AI reads one only when your request needs it. The one for films is [`mde`](.agents/skills/mde/SKILL.md) |
| **MCP servers** | Programs that give it more tools. Paste their `mcp.json` text or their command |
| **Plugins** | A folder that brings skills and servers together. Its servers stay off until you switch them on |
| **Automatic steps** | The engine checks the film after each change, and the AI corrects what it refuses. On request, it also repairs a failed video and reads its work again |

The **atelier** (workshop) connects all the films: components, sounds, styles and lessons are kept in `Documents/Motion Studio/Atelier`, as simple files linked together like notes. Your AI searches it before creating and keeps there what worked. An entry is only called validated if something proves it. How the knowledge is organised: [skills.md](docs/architecture/skills.md).

## MDE is also an MCP server

Claude Code, Cursor and other AIs can drive MDE from outside, with the MCP server in [`apps/mcp-server`](apps/mcp-server). It talks with the program on `127.0.0.1:4789`, so what the AI does appears in the window at the same moment.

The program writes the setup for you, in **Réglages** (Settings): "Copy for Claude Code" gives a command to paste in a terminal, and "Copy for another AI" the text for its `mcp.json` file.

| The AI can | With the tools |
| --- | --- |
| Create a project and write the film | `project_create`, `project_write` (a `film.mdsl` is compiled, its errors given with their line) |
| See the film before the render | `project_preview`: one picture with the requested moments, or twelve frames in a row |
| Render and follow the render | `project_render`, `project_render_status` |
| Reuse what worked | `atelier_search`, `atelier_use`, `atelier_save` |
| Work with sound and real videos | `check_sound`, `analyze_rhythm`, `project_prepare_video`, `study_video` |

The full list: [the MCP tools](docs/MCP_SPECIFICATION.md).

## How the pieces talk to each other

```text
You ──► window (Rust) ────┐
                          ├──► Rust program, 127.0.0.1:4789 ──► render queue ──► engines ──► MP4
Your AI ──► MCP tools ────┘         (API and live updates)
               │
               └── film.mdsl ──► ms-mde-lang ──► engines
```

The **atelier** (workshop) connects all the films: components, sounds, styles and lessons are kept in `Documents/Motion Studio/Atelier`, as simple files linked together like notes. Your AI searches it before creating and keeps there what worked; the Atelier page shows each thing as what it is: a picture, a sound to play, colours, code. An entry is only called validated if something proves it. How the knowledge is organised is described in [skills.md](docs/architecture/skills.md).

The window calls the program directly, without going through the network. What an AI does from outside appears there at the same moment.

## What is where

| Folder | What you find there | Language |
| --- | --- | --- |
| [`crates/ms-app`](crates/ms-app) | **The window**: films, editing, conversation with the AI, its tools and models, atelier, inspiration, voices, settings | Rust (egui) |
| [`crates/`](crates) | **The program**: opens the window, serves the API and the icon, keeps the render queue. **The 3D engine** ([`ms-scene`](crates/ms-scene)) draws the scenes that have volume | Rust |
| [`crates/ms-mde-lang`](crates/ms-mde-lang) | **The MDE language**: `film.mdsl`, the only format of a film, compiled for the engines, and the `mde-lang` command | Rust, no dependency |
| [`editors/vscode-mdsl`](editors/vscode-mdsl) | **Colours and snippets** for `film.mdsl` in VS Code, Cursor or Windsurf | JSON |
| [`packages/`](packages) | **The video engines**: drawing, animation, checks, sound | TypeScript |
| [`apps/mcp-server/`](apps/mcp-server) | **The socket for AIs**: the tools Claude Code uses | TypeScript |
| [`.agents/skills/`](.agents/skills) | **The know-how**: how to make a good film. The main one is [`mde`](.agents/skills/mde/SKILL.md) | Text |
| [`scripts/`](scripts) | **The commands**: render, check, speak, build the zip | JavaScript |
| [`docs/`](docs) | The explanations. Old plans are in [`docs/archives/`](docs/archives) | Text |
| [`benchmarks/`](benchmarks) | The tests that measure the quality of an AI's work | JSON |
| [`schemas/`](schemas), [`examples/`](examples) | The internal format of the engines, and example films | JSON, MDE |

Your projects and your test films (`films/`, `entrainement/`) stay on your computer and never go to GitHub. The database and the temporary files go in the system's data folder (`%LOCALAPPDATA%\MotionStudio` or `~/.local/share/MotionStudio`).

## Working on MDE

You need Rust, Node 24, FFmpeg and Chrome.

```powershell
npm ci
cargo run -p ms-app --example ouvre -- --donnees tmp/essai
```

This opens the window with its data apart. The rules and the checks are in [CONTRIBUTING.md](CONTRIBUTING.md).

Before a pull request, the same checks as the pipeline:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run docs:check
```

The rules are in [CONTRIBUTING.md](CONTRIBUTING.md). When an API, an MCP tool or a skill changes, [`docs/doc-map.json`](docs/doc-map.json) says which page must follow.

### Building the program to download

```powershell
cargo build --release -p ms-runtime -p ms-scene -p ms-mde-lang -p ms-colis
node scripts/make-package.mjs --program target/release/MotionStudio.exe --out paquet/MotionStudio
node scripts/check-package.mjs paquet/MotionStudio
```

`make-package` puts `paquet/MotionStudio-Installer.exe` next to it, the only file a person launches on Windows: it installs, updates and uninstalls. The last command uses the package the way a new person would: launch it, create a project, render it with a voice, check the video.

### From code to download

```mermaid
flowchart LR
  D[Start] --> R[Rust program] & M[AI tools] & V[Video engines] & D3[3D engine] & T[Documentation]
  R & M & V & D3 & T --> F[Build<br/>Windows, Linux] --> E[Try<br/>Windows, Linux] --> A[Rehearse the release] --> B[Summary]
  B -. on main .-> L[Release]
```

- **Rapide** (`.github/workflows/rapide.yml`) runs on every push of a working branch: the checks only, side by side.
- **Pipeline** (`.github/workflows/pipeline.yml`) runs on `main`, on a pull request, or by hand. The zips that were tried stay for 30 days at the bottom of the run's page.
- **Release** (`.github/workflows/release.yml`) publishes, without rebuilding them, the zips of the last successful pipeline on `main`. It starts by itself, or by hand: Actions, Release, "Run workflow".
- **The version** comes from the commit messages: `fix:` gives 0.1.1, `feat:` gives 0.2.0. `docs:`, `ci:` or `refactor:` alone publish nothing. By hand, you can choose the level.

## Documentation

| To | Read |
| --- | --- |
| Use MDE, without code | [How it works, in pictures](docs/COMMENT_CA_MARCHE.md) |
| Write a film | [The language `film.mdsl`](.agents/skills/mde/references/film-mdsl.md), [the skill `mde`](.agents/skills/mde/SKILL.md) |
| Understand the program | [The architecture](docs/ARCHITECTURE.md), [the 3D engine](docs/architecture/moteur-3d.md), [the data](docs/DATA_MODEL.md) |
| Connect an AI | [The MCP tools](docs/MCP_SPECIFICATION.md), [the skills](docs/SKILLS_SPECIFICATION.md) |
| Follow the project | [The software plan](docs/PLAN_LOGICIEL.md), [the history](CHANGELOG.md), [the summary of the critiques and the audit](docs/architecture/synthese-comportements.md) |
| Long films | [The engine for long films](docs/architecture-v8/ARCHITECTURE_V8.md) and [its staging](docs/architecture-v8/V9_STAGING.md) |

## Licence

[Apache 2.0](LICENSE). Third-party tools keep their own.

## Credits

MDE was built with the help of Claude, ChatGPT, DeepSeek and Antigravity, and thanks to many free software projects: see [CREDITS.md](CREDITS.md).
