# From the web portal to a Rust application

Decided by the person on 29 December 2026: the interface moves entirely to Rust. It must first equal the portal, then go beyond it.
This file holds the state. Since 0.5.0, the window is the interface of the installed program. The example `ouvre` of `crates/ms-app` opens it alone, with its data apart.

**Since 0.5.1 the web portal is gone.** Voices, layouts and the network of the atelier are pages of the window.

## Why

Before 0.5.0, the program (`crates/ms-runtime`) was already in Rust, with its icon in the hidden icons area. It weighs 12 MB (measured on 29 December, without the window). But it showed its interface in the person's browser.

| Open at the same time | Today | With the Rust application | And with an AI started from the application |
| --- | ---: | ---: | ---: |
| Brave | 720 MB | 0 | 0 |
| Motion Studio | 250 MB | 50 to 150 MB | 50 to 150 MB |
| Claude | 1,200 MB | 1,200 MB | 200 to 600 MB |
| **Total** | **2,170 MB** | **1,250 to 1,350 MB** | **250 to 750 MB** |

The first column comes from the person. The others are **estimates**, to be replaced by measurements at step 1. Measured the same day: Claude's window takes 983 MB and its engine 595 MB, with seven engine processes open.
The render keeps its invisible browser to draw the films: that memory does not change.

## Where it stands, on 29 December 2026

The tool is **egui** (`eframe` 0.38.1). Slint was not measured: the comparison planned at step 1 was therefore not fully done.

| Part | State |
| --- | --- |
| Home, each film as a glass folder | Written |
| Workspace: the film takes the space, the chat bar is at the bottom | Written |
| Editing on request: timeline, move, duplicate, shorten, remove a shot, pull its end, auto-fold sidebar in Montage (restored on exit), clickable layer selection synced between timeline & scene panel with Layer Inspector (keyframe/lock/mute indicators and actions), per-track M/S/L pills + global audio gain readout, isolated `MM:SS.d` timecode, active shot badge, quick zoom (`-` / `Fit` / `+`), audio mute toggle, atomic `edition.rs` command contract & undo/redo, P1 `panneaux.rs` panels under `Volet::Courbes` (Keyframe/Graph Editor with `Linear`/`EaseInOut` curve preview backed by `EditionState`, Color Grading & Look with `Neutral`/`Cinematic`/`Warm`/`Noir` presets & `to_mdsl_snippet()`, collapsible Transform & Effects (`Transform2D`, `BlendMode`), Shape & Mask (`MaskSpec`, `MaskShape`), and Text Animator (`TextAnimatorSpec`, `TextSplit`, `TextPreset`) sections with MDSL copy/reset, 4-bus Audio Mixer `Voice`/`Music`/`SFX`/`Master` in `-48..+6 dB` with mute/solo, and compact live Render Queue summary from `Suivi`) | Written. The recorded voice does not follow the shots |
| Chat: thinking, steps, sub-agents, permission, connection | Written. Tried with Antigravity on 29 December 2026: a title from the atelier added in 33 s, one permission asked |
| Models page: 29 AIs, keys, exact model, usage | Written. The real Antigravity gave its 8 models and accepted the change |
| "Tools of the AI" page: skills, MCP servers, plugins, automatic steps | Written (`outils.rs`). Skills and servers not yet tried with a real AI at work on a film |
| One-click connection: the browser opens, the missing program is installed | Written for ChatGPT, Copilot, Grok and OpenCode; Antigravity, already installed, connects the same way. Gemini, Cursor, Kimi, Vibe and Qwen send to their own page |
| Gauge of the AI's memory, in the conversation | Written |
| Making the video: quality, progress, stop, the picture being drawn | Written (`rendu.rs`) |
| Playing the real video with sound | Written (`lecteur.rs`, `son.rs`): FFmpeg reads, the sound leads |
| Remarks on the picture, given to the AI | Written |
| "Edit a video of me": choose or drop a filmed video | Written (`accueil.rs`). Not tried with a real person's video |
| Atelier: one way of showing for each kind of thing | Written (`atelier.rs`). Its network (`reseau.rs`) and its layouts (`mises.rs`) too |
| Inspiration: a video goes in, an AI looks at it, its skills go to the atelier | Written (`etude.rs`, `inspiration.rs`). Tried with Antigravity on 29 December 2026: five skills from a film of 60 s, in 104 s |
| Settings, French and English everywhere | Written (`reglages.rs`, `ms-core/src/langue.rs`) |
| Voices | Written (`voix.rs`) |
| Several films open, one conversation each, kept after a restart | Written (`fenetre.rs`, `memoire.rs`) |
| Exports: GIF, MP4, zip, with progress and stop | Written (`ms-films/src/export.rs`) |
| Files dropped in the bar, effort in one click | Written (`jointes.rs`, `barre.rs`) |
| Dictation | Written (`micro.rs`, `ms-films/src/ears.rs`). Real speech not tried yet |
| An address of one's own, usage by AI, model and project | Written (`modeles.rs`) |
| Window in `ms-runtime`, closing to the hidden icon, startup rollback check (`marque_tentative_ou_restaure`) | Written (`bureau.rs`, `tray.rs`, `main.rs`) |
| Linux | Built and tested on GitHub's machines. The window opens there on Ubuntu 22.04 and 24.04, on a virtual screen. It needs `libxkbcommon-x11-0`, which GNOME and KDE already bring. Not seen on a real Linux desktop |

The AIs are in `crates/ms-agents`, without a window: two ways of speaking (`acp.rs`, `service.rs`), a single language of events. Antigravity speaks ACP with `agy acp`, checked on the PC up to its connection request.

**The exact model.** With an account, the program gives its own list (`session/new`), and the choice is sent before the first question. If it refuses, the conversation stops and says so: never another model without a word.

**The tools of the AI** (`capacites.rs`, `mcp.rs`, then `outils.rs` for the page). Kept in `capacites.json`, `skills/` and `plugins/` in the data folder. A program with an account receives the servers as they are. An AI with a key or on the PC has two doors, `voir_outils` and `appeler_outil`: a server is started at its first use. The values of `env` go in the Windows vault; a command that carries a key is refused. Not taken yet: servers at an internet address, the hooks and commands of plugins, and keeping keys on Linux.

**What is asked** (`permis.rs`). Four levels: free, noted in the conversation, asked, refused. In the folder of the film, everything is free to write except two things:
- a `*.promises.mdsl`, to write, create, rename or delete: an AI that could change what the film must respect would always pass the check. It waits for the person's yes;
- a `film.json`, always refused, with or without a `film.mdsl`: the program makes it. The AI is told to write `film.mdsl`, and the conversation notes the refusal.

The question names the file and the reason. `..`, capitals, links and shell commands (`echo >`, `Set-Content`, `cp`, `mv`…) lead to the same question, and "always allow" of the AI's program is not offered for these files. A script whose code is not visible in the command is asked as before, without naming the file. What an AI's program does without announcing it to the window cannot be stopped here.

**The automatic steps** (`harnais.rs`). After a change of `film.mdsl`, or of a drawing beside it, the film is compiled, then `validate-mde.mjs` reads it in about a second (measured). A refusal goes back to the AI, two times at most. Identical `error` message+suggestion pairs are deduplicated into one compact `(xN)` line listing affected locations (up to 8 distinct locations inline) and capped at 2,400 characters. `Harnais` also tracks the normalized fault signature (`derniere_faute`, reset by `demande()` or a passing check) and stops auto-retrying immediately if a subsequent round reproduces the exact same fault. Repairing a failed video and reading the film again cost tokens: they are off until the person switches them on.

**Fewer tokens** (`service.rs`, `mains.rs`). At each step, an AI reads the whole conversation again.
- Before hard truncation, `dedupe_repeated_reads` elides older duplicate results (> 300 characters) for identical read-only tool calls (`project_read`, `get_skill`, `Read`, `lire_fichier`, `voir_film`, canonicalized by JSON arguments) with a 1-line compact stub, keeping the newest copy intact.
- What was read or written long ago is replaced by its first words once the conversation passes 120,000 characters, or 55% of a smaller memory. It is done by half and in one go, so the start stays the same in between and the services that keep it charge less for it.
- One result never takes more than half of the room left.
- `voir_outils` gives names and one sentence, and the shape of a tool only when asked: 2,140 characters instead of 44,421 for the tools of Motion Studio (measured).
- Its own server starts in its light mode, `MDE_OUTILS=film`: 20 tools shown, the others one call away.
- The atelier is searched with the words of each request. What fits well is named, three things at most, and `prendre_atelier` copies it into the film. In `0.7.1`, `finish` (formerly `finition`) is excluded automatically on films using `scene-3d` / `scene-hdr`, ungeneralized single-project `candidat` items are down-ranked, and the assistant prompt explicitly allows `.tsx`, `.wgsl`, and `donnees/*.json` alongside `film.mdsl`.
- Under 12,000 tokens of memory, the gauge says how to enlarge it.

**"Se connecter"** (Connect) (`porte.rs`, `pose.rs`). If the brand's program is missing, the application takes the official package on npm, at the version named by the main package, checks its SHA-512 fingerprint, then stores it in `ia/` in the data folder. Without a correct fingerprint, nothing is kept. The program then opens the browser; only "connected" comes back to the application. It stops with the window. There is no update of these programs yet.

**The gauge** (`jauge.rs`, `memoire.rs`). The total and the size come from the AI: `usage_update` for ACP, the list of models for the services. The breakdown is estimated from the words that went through the application, and the screen says so. From 80%, it offers to start afresh. A price is shown only if the AI announces it.

## Rules

- The application is a new part of the same program: `crates/ms-app`, started by `ms-runtime`. It calls `ms-films` directly, without going through the network.
- The local server and the MCP tools all stay. What an AI does from outside is seen in the window at the same moment.
- Closing the window destroys it and gives back its memory. The icon stays, the renders continue. Only "Quitter" (Quit) stops everything.
- The working cycle of each screen is in `.claude/rules/interface.md`: photo, writing, impeccable, anti-slop, comparison, opinion.

## Steps

| | Content | Finished when |
| --- | --- | --- |
| 1 | **Trial that chooses the tool.** The same simple Home page, with egui and with Slint: the portal's fonts, rounded picture, shadow, scrolling, a surface of the 3D engine | Memory open and closed, startup, smoothness and likeness measured on the small PC. Only one tool remains |
| 2 | **The window.** Navigation, light and dark theme, two languages, keyboard, hidden icon, a single copy at a time | Closing then reopening ten times does not make the memory grow |
| 3 | **Home and Settings** | Accepted by the person |
| 4 | **Creation.** Video with sound, live drawing, remarks on the picture, editing timeline, code of the film, versions | A remark reaches the AI; a shot changes through the timeline or through the code |
| 5 | **The AIs**: chat, direct connection, API keys, models on this PC, sub-agents | A ten-second film made without leaving the application, with one AI from each door |
| 6 | **Voices, Library, Atelier** and its living network | Accepted; the network stays smooth |
| 7 | **Going beyond**: see below, then remove the old portal | The person's opinion |

## The difficult parts

| Part | Why | First idea |
| --- | --- | --- |
| The video and its sound | Neither of the two tools plays it alone: to be checked | **Done differently**: FFmpeg, already in the package, reads the pictures and the sound; the same code serves Windows and Linux |
| The animated home | Written with GSAP and SVG drawings | Redo it with `ms-scene`, in real 3D |
| The atelier's network | 365 lines of drawing | The computation (`living-graph.ts`) can be translated; the drawing goes to the graphics card |
| The quality of the text | The browser excels at it | Compared at step 1, small and large |
| Screen readers and the keyboard | Given by the browser | AccessKit, to be checked in both tools |

## The AIs in the application

Requested on 29 December 2026: the twenty most used AIs, connected directly or by API, with a clear chat and sub-agents. The application can still be driven from outside through the MCP, as today.

Three doors, a single chat:

| Door | Who pays | For whom | How |
| --- | --- | --- | --- |
| **Direct** | The person's subscription | Codex (ChatGPT), Gemini, Copilot, Cursor, Grok, Kimi, Mistral Vibe, OpenCode, Junie, Kiro, Cline | Each brand's program, already installed and connected by the person, started through the open protocol ACP |
| **By API key** | Per use | OpenAI, Anthropic, Google, DeepSeek, Qwen, Kimi, Z.ai (GLM), MiniMax, Mistral, xAI, Meta, Groq, OpenRouter | Two message shapes are enough: OpenAI's and Anthropic's |
| **On this PC** | Nothing | LM Studio, Ollama | Same shape as OpenAI, local address |

- A model that cannot call tools cannot make a film: it is shown as such, not hidden.

## 0.7.8 additions

- **Capture & clip import (`crates/ms-app/src/capture_ui.rs`, `accueil.rs`)**: screen/camera capture panel wired to `ms_films::capture::CaptureSession`, FFmpeg device discovery, interrupted-take recovery, clip import, and `CreatorProfile`.
- **Timeline silence zones (`crates/ms-app/src/frise.rs`, `ecran.rs`)**: renders detected silence spans on the Voice track with a `Silences` toggle wired to `ms_films::montage`.
- **Project details & live preview sync (`crates/ms-app/src/projet_pages.rs`, `atelier.rs`, `fenetre.rs`)**: `ProjectDetailsCard`, `LivePreviewSync` (`Proxy` / `Auto` / `Hd`), and automatic `StudioViewState` persistence in `studio-state.json`.
- A key is typed in the application and goes into the Windows vault. Never in a file, a journal or a film.
- The application never asks for, reads or keeps a password or a subscription token. Anthropic [forbids](https://code.claude.com/docs/en/legal-and-compliance) third-party software from offering the claude.ai connection, or from sending requests through a subscription, without an agreement. Reread on 29 December 2026: the direct door for Claude, written and working up to the sign-in, was therefore removed before 0.5.0. Claude works here with a key. With a subscription, the person keeps their own Claude Code, connected from the Settings through the MCP server. If Anthropic agrees one day, the code is in the history: `git show caa662e:crates/ms-agents/src/claude.rs`.
- Antigravity: `agy acp` starts it in the application, and `agy mcp add` gives it Motion Studio's tools from outside.

**The conductor.** For the "key" and "on this PC" doors, the application runs the loop itself: method of the `mde` skill, tools of the MCP server, token budget, stop at any moment.
The sub-agents have a role, a short context and limited tools: writing, picture, sound, review. Each writes its own scene, never the same one. On 8 GB, a single render at a time, whatever their number.

## The Creation screen

Redone on 29 December at the person's request: they did not like the first attempt, with the timeline and a panel always open.

| Zone | Content |
| --- | --- |
| Centre | The film, in the whole space, with the light of the shot behind it |
| Bottom | The chat bar, the same as on the home page |
| Left | The AI's icon opens the conversation |
| When editing | The timeline comes from below, the shot and its code come from the right. **Watch** and **Editing** are two modes in the header of the film (key M), always in view: the window no longer asks |

- The code follows the chosen shot: clicking a shot shows its lines. A mistake is stated under its line, and the film keeps its last correct version.
- Each action of the AI is a short line that unfolds. A change shows before and after, and can be undone.
- A change made by hand and a change by the AI go through the same path: same checks, same way back.

## A window people already know how to read

Requested on 30 December 2026: people found the window confusing. Seen on its pictures before the change: ten drawings without words on the left, two of them grey with no reason given; the AI to choose hidden in a small button of the bar; editing offered in three places (a question over the film, a button of the bar, the key M); no name of the program anywhere on screen.

Each answer is taken from a tool people already use, so it reads at a glance:

| Taken from | Here | Code |
| --- | --- | --- |
| VS Code, DaVinci Resolve, Claude: a side bar with words | Name of the program, then **Create** (your films, the open film by its title, the chat), **Library** (atelier, inspiration, voices), **Artificial intelligence** (models, tools), and Settings at the bottom. Ctrl B folds it to its drawings, kept in `fenetre.json` | `fenetre.rs` (`rail`), `ms-style` `rangee`, `section` |
| VS Code, After Effects: a status bar | The AI that answers, green, or red with "click to choose one"; the video being made, which opens its film; Ctrl P; the version | `pied.rs` |
| VS Code, Claude Code: a command palette | Ctrl P: pages, open films, actions (new film, edit a video of me, editing, theme, language, menu, shortcuts). Accents and word order do not matter | `palette.rs` |
| Premiere, After Effects: the home screen | An empty home page says how it works in three steps, with their buttons, and offers three ways in. With films but no AI, step 1 stays at the top | `accueil.rs` (`etape`, `depart`) |
| Premiere workspaces, Resolve pages | **Watch / Editing** in the header of a film. The question that came over the film and the "Editing" button of the bar are gone | `ecran.rs` (`tete`), `ms-style` `segment` |

Not done yet: one name for the program on screen and in the README ("Motion Studio" in the window, "Motion Design Everything (MDE)" in the README) waits for the owner's choice.

## 0.7.6: IDE left sidebar, dark-mode layering, adaptive preview, remote plugins

- **Left IDE AI sidebar** (`fenetre.rs`, `barre.rs`, `trace.rs`, `discussion.rs`): resizable `320–560 px` left drawer docking the composer on `Page::Creation`, `Chat`/`Sessions` header tabs, revealed-only `tool_group_summary`, opaque activity rail, live reasoning block timer, and code/diff/terminal expanders.
- **Background Layering & 4/8 px tokens** (`crates/ms-style`): `page < panneau < surface < eleve < survol`, `filet_fort`, `discret`, `avert`, and `espace` spacing/radius constants applied to `menus::cadre` and popovers.
- **Adaptive Smart Preview** (`lecteur.rs`, `images.rs`, `ecran.rs`): `Auto / Proxy / HD` mode toggle with `<= 640 px` proxy frames during playback/scrubbing and HD frames on pause/settle.
- **Atelier redesign & remote plugin catalog** (`atelier.rs`, `outils.rs`, `ms-agents/src/catalogue.rs`): elevated card grid, structured inspector, and SHA-256-verified `.tar.gz` catalog installation (`MDE_PLUGIN_CATALOGUE_URL`, cached in `catalogue.json`).

## 0.7.7: what the AI of the window may do

- **An unknown tool of Motion Studio waits for a yes** (`permis::outil`). Each tool of the server has its class in `schemas/mcp-tools.txt` (`free`, `note`, `ask`), read by the window and checked against the server by `apps/mcp-server/src/tools-list.test.ts`: a new tool that is not written there asks before it runs.
- **Plugins only over `https://`** (`catalogue::adresse_sure`): in plain `http://` anyone on the network could change the list, and with it the fingerprint the archive is checked against.
- **Ed25519 signature verification for the plugin catalog** (`catalogue::verifie_signature`, `catalogue::cle_depuis`, `catalogue::parse_catalogue_verifie`, `catalogue::cherche_catalogue_avec_cle`): mirrors `crates/ms-maj/src/cle.rs`. Whenever a public key is configured (`MDE_PLUGIN_CATALOGUE_PUBKEY`, `MDE_PLUGIN_CATALOGUE_PUBKEY_FILE`, or passed explicitly), fetching a remote catalog requires a valid detached `.sig` base64 signature over the exact raw JSON bytes; missing, malformed, wrong-key, or tampered catalogs (and invalid configured keys) are rejected.

## Ideas taken from "Aqui Studio"

Video shown by the person: an editing application made by a creator, connected to his AI subscription.

| His idea | With us |
| --- | --- |
| Styles shown through real videos, with a sentence and "what it is made for" | The Library becomes styles you watch moving, chosen before writing |
| Paste the link of a video to draw a style from it | Study a video that is **the person's own** or free to use, keep rhythm, framing and text, then delete the copy. Never copy a work |
| Three tasks at the top of the home page: to edit, to publish, failed | The home page says what is waiting for the person: feedback to read, render finished, render failed |
| Sound bank to listen to, then choose | Our free sound effects and music, with their licence |
| "Agent connected" always visible | The connected AI, at the bottom of the menu |

## Going beyond the portal

- The drawing in progress shown directly, instead of a photo every 1.5 seconds.
- The progress of the render on the taskbar icon, and a Windows notification when it is finished.
- Drag a picture, a sound or a 3D model into the window to add it to the film.
- The 3D engine in the interface itself, not only in the films.
- Opening in less than a second: to be measured.

## Updates

From the next release on: `nouvelle.rs` shows a band at the top of the first page when GitHub has a newer version, downloads only the changed files, and restarts into it. The settings have a row "Mises à jour". The work is in `crates/ms-maj`; see [mise-a-jour.md](mise-a-jour.md).

## Observability & live profiling

- `sessions.rs` adds `App` / `System` / `All` flamegraph scope toggles, 4 base live summary cards (Duration, Peak RAM / GPU, Warnings / Errors, Redraws / Exports / SQL) plus optional bilingual P50/P95/P99 frame-time and peak VRAM cards rendered only when present, 2-second auto-refresh while a session is `RUNNING`, and an explicit waiting state before the first flush.
- `fenetre.rs` reports the selected `wgpu` adapter (`backend`, `name`, `device_type`) and frame redraw count via `ms_app::set_session_observers`, and wraps `Fenetre::ui` in an `ms_app::frame_ui` tracing span (whose duration feeds `ActiveSession::record_frame_ms` in `crates/ms-runtime/src/diary.rs`).
