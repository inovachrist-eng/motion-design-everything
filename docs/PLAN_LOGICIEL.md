# Plan: MDE, software to download

State: accepted on 27 December 2026. One commit per lot, one proof at the end of each lot. Progress is in the table of lots.

## Decisions made

| Subject | Choice |
| --- | --- |
| Platforms | Windows x64 and Linux x64. No 32-bit. |
| Render browser | Downloaded at the first launch, fixed version, fingerprint checked |
| Voice | Edge online with a warning; Piper offline as an option, after checking the licence of each voice |
| Licence | Apache-2.0 |
| Audience | Creators who are not developers and who have Claude Code |
| `apps/dashboard` | Removed: the portal replaces it, the old one stays in Git |
| Workspace | A folder chosen by the person or by the AI. One project = one folder |
| MCP tools | About 15, the old ones behind an option |
| Projects of the portal | The film folders created by the AI |
| Build and tries | GitHub Actions, on a pushed branch |
| Portal | React and React Router, compiled to HTML, CSS and JS, served by Rust |

## The repository, arranged for someone who arrives

| Folder | Role |
| --- | --- |
| `portail/` | The interface, in React |
| `crates/` | The program, in Rust |
| `packages/` | The video engines |
| `apps/mcp-server/` | The tools the AI uses |
| `.agents/skills/` | The know-how |
| `scripts/` | The commands |
| `docs/`, `docs/archives/` | The explanations; the old plans |

No other file imports them, so to be removed if you agree: `apps/render-worker`, `packages/media-engine`, `packages/scene-library`, `packages/video-engine`.

## Where the files go

A project is a folder, with a single path to give to the AI:

```text
<workspace>/le-pain-leve/
  VISION.md     the idea, written at creation
  film.json     the film
  medias/  voix/
  sorties/      v01.mp4, v02.mp4: only finished videos
```

The workspace is chosen in the Settings, or with the MCP tool `workspace`. At the start, it is `Vidéos/Motion Studio` (`films/` when working in the repository).

Everything else (database, caches, render drafts, browser) goes in `%LOCALAPPDATA%\MotionStudio` on Windows and `~/.local/share/MotionStudio` on Linux.

## Architecture

```text
Development                            Delivered product
portail/ (React, Vite, port 4790)      MotionStudio (Rust, 127.0.0.1:4789)
   │ /api and /api/ws relayed             ├── /          the compiled portal, in the executable
   ▼                                      ├── /api/*     the API layer
MotionStudio (Rust, port 4789)            ├── /api/ws    live: steps, progress, errors
                                          ├── /mcp       Claude Code
                                          └── SQLite queue → Node engines, browser, FFmpeg
```

The logic comes from the ESP32 portal of SCL Service Game: compiled React, served by the native program, a single API client, a contract tested on both sides.

| In SCL (C++) | In MDE (Rust) |
| --- | --- |
| `sync-dist-to-cpp` copies the portal into the board | The portal is included in the executable: no path to find |
| `services/api.ts`, a single HTTP client | `services/api/`, a single client, timeouts, errors with a code |
| `CONTRAT.md` and `esp32Routes.test.ts` | TypeScript types and API reference generated from Rust; CI fails if they differ |
| Queue of one request at a time, to spare the board | Not needed here: Rust answers in parallel |
| `HashRouter` (`#/admin`) | Normal addresses (`/films/x`), Rust returns the portal for unknown pages |
| Polling every 3 s | WebSocket, resuming after a cut |

The portal never reads a file or SQLite: everything goes through the API. The MCP uses the same API and the same queue.

### The portal

```text
portail/src/
  app/          routes, theme, language
  pages/        one page = fewer than 100 lines
  features/     films, rendus, connexion, voix, docs, reglages
  services/     api/ (client, generated types), direct.ts (WebSocket)
  hooks/  components/  locales/  assets/ (embedded fonts)
```

| Address | What you do there |
| --- | --- |
| `/` | See what is running, what failed, the latest videos |
| `/films`, `/films/:id` | Open a film: scenes, files, versions, video |
| `/rendus`, `/rendus/:id` | The queue, then the timeline of a render: steps, durations, errors |
| `/connexion` | Connect Claude Code, tokens, read-only |
| `/voix`, `/bibliotheque` | Listen to the voices; animated gallery of objects and transitions |
| `/docs/*`, `/reglages` | Offline help; language, theme, simultaneous renders |

## Lots

| Lot | Content | Finished when |
| --- | --- | --- |
| 1. The beautiful portal, connected | Visual direction, light and dark themes, sidebar, Home and Films with real data; single API client, generated types, errors with codes; portal included in the executable; origin check fixed | The executable alone, launched from another folder, shows the real films; captures at full size and at 390 px validated |
| 2. Portable package | Windows and Linux zip with engines, Node, FFmpeg, skills, fonts; first launch; no more hidden fallback render; busy port explained; a single instance | On a clean GitHub machine: unzip, launch, render a video with a voice, frames compared with the repository |
| 3. Render queue | A single SQLite queue, priority, pause, cancel, resume; live Renders page | 2 films requested together finish; time and memory measured with 1, 2 and 3 renders |
| 4. MCP through the port | `/mcp`, tokens, read-only, about 15 tools, Connection page | Claude Code connects in one command and renders a film; a write in read-only mode is refused |
| 5. Icon | Full menu, states, automatic start, Linux without an icon | Every action of the menu also exists in the portal and on the command line |
| 6. Languages | French, English, one file per language | A test fails if a key is missing |
| 7. `/docs` help | Offline guides, generated references | A new person goes from the zip to the first video with the help alone |
| 8. Motion design tools | Ranked list, choice by the user, then making them | Each chosen tool makes a film |

Change from the order requested: the portal moves from the fifth to the first lot, with its Home and Films pages. The other pages arrive with the lot that feeds them, so as never to show false data.

## Progress

| Lot | State |
| --- | --- |
| 1 | Done: embedded portal, real films, generated types, origin checked |
| 2 | Package built and tried by `.github/workflows/pipeline.yml`, published by `release.yml`. Left: compare the frames with those of the repository |
| 3 | Queue shared by the portal and the MCP, pause, stop, resume. Left: measure 2 and 3 simultaneous renders, change the priority from the portal |
| 4 | Six project tools added, over stdio. Left: `/mcp` through the port, tokens, read-only, sorting the old tools |
| 5 to 8 | To do |

## Known risks

- FFmpeg is embedded under GPL v3, with its licence and the address of its source code.
- GSAP: its free licence excludes some visual animation tools that compete with Webflow. To be settled before any publication.
- Pixabay sound effects: their licence forbids distributing them as separate files. The software to download does not contain them and computes its own (`soundFile`). Left: replace them in the public repository too, after a listening comparison.
- Segoe UI and Bahnschrift do not exist on Linux: free fonts embedded, existing films unchanged.
- Unsigned program: Windows may show a warning.
- Aligning a voice supplied by the user needs Python and a model: outside the first package.
