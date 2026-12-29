**English** · [Français](README.fr.md)

# Motion Design Everything (MDE)

<p align="center"><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/le-point-sur-les-i.mp4"><img src="docs/guide-visuel/le-point-sur-les-i.webp" width="100%" alt="Le point sur les i (Dotting the i's): an orange ball is the dot on the i of each word and travels through 3D letters, ten places, real videos and an endless zoom"></a></p>

<p align="center"><b><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/le-point-sur-les-i.mp4">▶ Watch the whole video, with sound</a></b> (1 minute)</p>

**"Le point sur les i"** ("Dotting the i's") was made by an AI with MDE. An orange ball is the dot on the i of each word, and each word shows one thing MDE can do:

| Word in the video | What you see |
| --- | --- |
| point (dot), vite (fast) | Animated drawing and typography, timed to the music |
| ligne (line), matière (material) | The 3D engine: metal, marble, wood, reflections, shadows |
| brille (shines) | A flat word that becomes a volume, shines and bends (WebGL) |
| ici (here) | The same word in ten 3D places |
| vie (life) | Real videos, then a jellyfish made of 150,000 points of light |
| infini (infinite), imagine | An endless zoom, and motion blur |

MDE makes motion design videos. You describe your video to an AI such as Claude Code, it writes the film, and MDE draws it, animates it and turns it into an MP4. Its own window, written in Rust and drawn by your graphics card, shows your films, plays them, edits them and talks with your AI. No browser is needed to use it.

Everything runs on your computer, on `127.0.0.1`.

<p align="center"><img src="docs/guide-visuel/lieux-3d.webp" width="100%" alt="Ten places drawn by MDE's 3D engine: desert, temple, pyramids, statue, city, mountains, sea, studio, village and forest"></p>

**New to MDE?** Read [How it works, in pictures](docs/COMMENT_CA_MARCHE.md), no code involved. **Want to try it?** Take the zip from the [latest release](https://github.com/inovachrist-eng/motion-design-everything/releases/latest).

## A workshop for the AI you choose

MDE works for video the way a coding agent works for code: the AI reads your film, changes it, checks it and tells you each step.

| You choose | What it does |
| --- | --- |
| **The AI, and its exact model** | On your PC with Ollama or LM Studio, with a key, or with an account you already have such as Antigravity. The model you pick is the one that answers |
| **Skills** | Methods in a folder with a `SKILL.md`. The AI reads one only when your request needs it |
| **MCP servers** | Programs that give it more tools. Paste their `mcp.json` text or their command |
| **Plugins** | A folder that brings skills and servers together. Its servers stay off until you switch them on |
| **Automatic steps** | The engine checks the film after each change, and the AI corrects what it refuses. On request, it also repairs a failed video and reads its work again |

It is made for small computers and small budgets. What the atelier already holds is proposed before anything is written again, tools are described only when they serve, and what was read long ago leaves the conversation. The list of tools sent to the AI went from 51,747 to 18,665 characters (measured).

MDE is also an MCP server itself: Claude Code and others can drive it from outside.

## What is where

| Folder | What you find there | Language |
| --- | --- | --- |
| [`crates/ms-app`](crates/ms-app) | **The window**: films, editing, conversation with the AI, its tools and models, atelier, settings | Rust (egui) |
| [`crates/`](crates) | **The program**: opens the window, serves the API and the icon, keeps the render queue. **The 3D engine** ([`ms-scene`](crates/ms-scene)) draws the scenes that have volume | Rust |
| [`crates/ms-mde-lang`](crates/ms-mde-lang) | **The MDE language**: `film.mdsl`, a short text compiled into `film.json`. [Why and how](docs/architecture/mde-dsl.md) | Rust |
| [`portail/`](portail) | **The former portal**, in the browser: voices and layouts are still there | React |
| [`packages/`](packages) | **The video engines**: drawing, animation, checks, sound | TypeScript |
| [`apps/mcp-server/`](apps/mcp-server) | **The socket for AIs**: the tools Claude Code uses | TypeScript |
| [`.agents/skills/`](.agents/skills) | **The know-how**: how to make a good film. The main one is [`mde`](.agents/skills/mde/SKILL.md) | Text |
| [`scripts/`](scripts) | **The commands**: render, check, speak, build the zip | JavaScript |
| [`docs/`](docs) | The explanations. Old plans are in [`docs/archives/`](docs/archives) | Text |
| [`benchmarks/`](benchmarks) | The tests that measure the quality of an AI's work | JSON |
| [`schemas/`](schemas), [`examples/`](examples) | The film format, and examples | JSON |

Your projects and your test films (`films/`, `entrainement/`) stay on your computer and never go to GitHub. The database and the temporary files go in the system's data folder (`%LOCALAPPDATA%\MotionStudio` or `~/.local/share/MotionStudio`).

## How the pieces talk to each other

```text
You ──► window (Rust) ────┐
                          ├──► Rust program, 127.0.0.1:4789 ──► render queue ──► engines ──► MP4
Claude Code ──► tools ────┘         (API and live updates)
```

The **atelier** (workshop) connects all the films: components, sounds, styles and lessons are kept in `Documents/Motion Studio/Atelier`, as simple files linked together like notes. Your AI searches it before creating and keeps there what worked; the Atelier page shows each thing as what it is: a picture, a sound to play, colours, code. An entry is only called validated if something proves it. How the knowledge is organised is described in [skills.md](docs/architecture/skills.md).

The window calls the program directly, without going through the network. What an AI does from outside appears there at the same moment. The former portal goes through the API: its types are generated from Rust (`portail/src/services/api/types/`), so the two cannot contradict each other.

## Working on MDE

You need Rust, Node 24, FFmpeg and Chrome.

```powershell
npm ci
.\scripts\start-dev.ps1
```

The former portal opens on `http://127.0.0.1:4790`, with instant reload. To try the window with its data apart: `cargo run -p ms-app --example ouvre -- --donnees tmp/essai`. The rules and the checks are in [CONTRIBUTING.md](CONTRIBUTING.md).

## Building the program to download

```powershell
npm run build:portail
cargo build --release -p ms-runtime -p ms-scene -p ms-colis
node scripts/make-package.mjs --program target/release/MotionStudio.exe --out paquet/MotionStudio
node scripts/check-package.mjs paquet/MotionStudio
```

`make-package` puts `paquet/MotionStudio-Installer.exe` next to it, the only file a person launches on Windows: it installs, updates and uninstalls.

The last command uses the package the way a new person would: launch it, create a project, render it with a voice, check the video.

## From code to download

```mermaid
flowchart LR
  D[Start] --> R[Rust program] & P[Portal] & M[AI tools] & V[Video engines] & D3[3D engine] & T[Documentation]
  R & P & M & V & D3 & T --> F[Build<br/>Windows, Linux] --> E[Try<br/>Windows, Linux] --> A[Rehearse the release] --> B[Summary]
  B -. on main .-> L[Release]
```

- **Pipeline** (`.github/workflows/pipeline.yml`) runs on every push. The zips that were tried stay for 30 days at the bottom of the run's page.
- **Release** (`.github/workflows/release.yml`) publishes, without rebuilding them, the zips of the last successful pipeline on `main`. It starts by itself, or by hand: Actions, Release, "Run workflow".
- **The version** comes from the commit messages: `fix:` gives 0.1.1, `feat:` gives 0.2.0. `docs:`, `ci:` or `refactor:` alone publish nothing. By hand, you can choose the level.

## Going further

- [The software plan](docs/PLAN_LOGICIEL.md): what is done, what comes next
- [The architecture](docs/ARCHITECTURE.md), [the 3D engine](docs/architecture/moteur-3d.md), [the data](docs/DATA_MODEL.md), [the MCP tools](docs/MCP_SPECIFICATION.md), [the summary of the critiques and the audit](docs/architecture/synthese-comportements.md)
- [The engine for long films](docs/architecture-v8/ARCHITECTURE_V8.md) and [its staging](docs/architecture-v8/V9_STAGING.md)
- [The history](CHANGELOG.md)

## Licence

[Apache 2.0](LICENSE). Third-party tools keep their own.

## Credits

MDE was built with the help of Claude, ChatGPT, DeepSeek and Antigravity, and thanks to many free software projects: see [CREDITS.md](CREDITS.md).
