**English** · [Français](README.fr.md)

# Motion Design Everything (MDE)

**You describe a video. Your AI writes it. MDE draws it, animates it and gives you the MP4.**

Free and open source, for Windows and Linux. Everything runs on your computer, on `127.0.0.1`.

<p align="center"><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/caret.mp4"><img src="docs/guide-visuel/caret.webp" width="100%" alt="Caret: a blue text cursor types a line, becomes a 3D object, falls with eighty dominoes, turns into 200,000 points of light and travels through eight places"></a></p>

<p align="center"><b><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/caret.mp4">▶ Watch the whole video, with sound</a></b> (1 minute)</p>

<p align="center">
  <a href="#get-started-in-four-steps">Get started</a> ·
  <a href="#the-mde-language-filmmdsl">The MDE language</a> ·
  <a href="#a-workshop-for-the-ai-you-choose">Your AI</a> ·
  <a href="#mde-is-also-an-mcp-server">MCP</a> ·
  <a href="#working-on-mde">Contribute</a> ·
  <a href="#documentation">Docs</a>
</p>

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
| **2. Install** | Windows: launch `MotionStudio-Installer.exe`. Linux: `./MotionStudio`. The window opens |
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

### Why `.mdsl`?

Reproducible measurements without AI ([benchmark/json-vs-mdsl.mjs](benchmark/json-vs-mdsl.mjs), [results](benchmark/results-json-vs-mdsl.json), 2026-12-30, v0.7.4) and the B02 baseline ([mesures.json](benchmark/baseline/B02/mesures.json), 2026-12-28):

| Metric | `film.json` | `film.mdsl` | Label |
| --- | --- | --- | --- |
| Caret size (bytes / lines) | 103,425 B / 2,989 lines | 7,303 B / 161 lines (-92.9%, 14.16× smaller) | measured (2026-12-30, v0.7.4) |
| Caret tokens (`ceil(chars / 4)`) | ~25,856 | ~1,826 (-92.9%) | estimated (`chars / 4`) |
| Caret parse / compile time (median, 10 runs) | 0.405 ms (`JSON.parse`) | 92.968 ms (`mde-lang compile` debug, includes spawn) | measured (2026-12-30, v0.7.4) |
| NEXORA size (bytes / lines) | 12,613 B / 1 line (minified) | 9,468 B / 285 lines (-24.9%, 1.33× smaller) | measured (2026-12-30, v0.7.4) |
| NEXORA tokens (`ceil(chars / 4)`) | ~3,154 | ~2,364 (-25.0%) | estimated (`chars / 4`) |
| NEXORA parse / compile time (median, 10 runs) | 0.145 ms (`JSON.parse`) | 32.691 ms (`mde-lang compile` debug, includes spawn) | measured (2026-12-30, v0.7.4) |
| Pre-render errors caught (6-case corpus) | 1 / 6 (`broken-syntax` only) | 6 / 6 (5 errors: `english-only`, `unknown-setting`, `invalid-color`, `duplicate`, `brace`; 1 warning: `unit`) | measured (2026-12-30, v0.7.4) |
| Live AI session (B02 NEXORA) | 24.6 min, 84 tool calls, 4,364,979 cache-read, 252,169 cache-write, 86,257 output tokens | prepared in [benchmark.yml](.github/workflows/benchmark.yml) | measured (2026-12-28) / not run |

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
