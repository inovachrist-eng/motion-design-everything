# Audit of 0.5.0, and the plan of 0.5.1

Made on 29 December 2026, on `main` at `a0ad4be`, before any file was changed. Every line says where its proof is. Figures come from the text journals and the database of an installed 0.5.0, without titles, paths or contents.

## 1. State of the repository

| Subject | Found | Proof |
| --- | --- | --- |
| Version | 0.5.0, published | `Cargo.toml`, tag `v0.5.0` |
| Branches | only `main`; the dead ones were removed | `git branch -a` |
| Pull requests | 9, all merged; no open issue | `gh pr list --state all`, `gh issue list` |
| Pipeline | green at `a0ad4be`, 14 stages | run 52522738225 |
| Program | 37,539 lines of Rust; the window is egui, not a web page | `crates/ms-app` |
| Still on the web | voices, layouts, network of the atelier | `portail/src/features/{voice,library,atelier}` |
| Asked and not made | microphone and attached picture in the bar, text behind a person, automatic publishing | `docs/architecture/plan-et-verite.md` |

## 2. "Neon" and "DeepSeek"

**Neon is not a database.** The repository has no database, sign-in or branch of that name: `git grep -i neon` finds only words about light, `git log --all --grep=neon` finds nothing. The program has no account of its own, so no server session either. The only Neon that exists here is **Gemini Neon**, a model that Antigravity offers (`gemini-4-neon`, read from its answer to `session/new`). #22 is therefore about leaving an AI account.

**DeepSeek is broken with tools.** `service.rs` reads `reasoning_content`, shows it, and never sends it back. The [DeepSeek documentation](https://api-docs.deepseek.com/guides/thinking_mode) says a request with `tools` must return it in full, or gets a 400. Thinking is on by default there, so the first tool call of DeepSeek ends in an error. The price is also absent (its answer has no `cost`), and the effort cannot be chosen (`reasoning_effort`: `low`, `high`, `max`).

## 3. What the journals say

Two sessions of the installed 0.5.0: 301 requests in the first, 9 refused; 30 in the second, 3 refused.

| Seen | Measured | Cause |
| --- | --- | --- |
| `GET /api/films/{id}` refused | 7 of 12, then 3 of 6 | The AI is never told the id of its project (`discussion.rs`, `consigne`). `project_write` accepts a folder, `project_get`, `project_remarks` and `project_render` accept only an id (`library.rs`, `entry`), so the folder it knows is refused |
| `project_remarks` refused | 5 of 7, then 2 of 3 | same |
| `project_render` refused | 2 of 3 | same |
| `search_stock_media` refused | 8 of 17 | Wikimedia Commons answers "Search is currently too busy"; tried again today, 4 of 4 failed on Commons, Openverse answered. Pexels asks for a key |
| `GET /api/system` slow | up to 6.8 s | starts Node and FFmpeg again at each call to read their version (`places.rs`, `system_state`) |
| `GET /api/atelier/search` slow | 6.4 s the first time | the whole atelier is read at the first search |
| Start | 8.8 s cold, 0.49 s after | reading from the disk |
| Why a request was refused | not written | `journal.rs` keeps the address and a count, never the code |
| A render | 5 min 40 s for 901 pictures, 336 ms each | expected on this computer; 912 MB of memory left at the lowest |

Reading a video, measured on the same computer: the first picture takes 230 to 650 ms, because `lecteur.rs` starts a new FFmpeg at each move. Five seconds of film are read in 0.45 to 1.2 s, so steady reading is not the problem: moving in the film is. Hardware decoding is slower here (1.6 to 1.7 s): not kept.

## 4. Harness, skills, permissions

- **Permissions (#4).** `acp.rs` lets 10 reading tools pass. Everything else asks: `project_write`, `project_preview`, `atelier_use`, a render, a change of file. The normal path of a film asks at every step.
- **Way around (#16).** Proven by a real project of the same day, on the very request of this mission. The AI wrote two Python programs beside Motion Studio (242 and 1,080 lines), drew 225 pictures and made the GIF and the MP4 itself. `film.json` holds six layers that replay that finished video. Four reasons: no tool cuts out a subject, reads a pose or a palette; no component of that kind; no GIF; the instruction never forbids it.
- **Nobody looks (#17).** The automatic check reads `film.json` as text (`harnais.rs`). An AI connected by key can never see a picture: `mcp.rs` replaces each one by "(a picture you cannot see here)".
- **Skills (#11).** 5 skills, 23 pages for `mde`. They still speak of the portal, and nothing says what to do when a tool is missing.
- **Tools.** 32 tools. `project_list` and `project_get` exist but are hidden in light mode, the one the window uses (`families.ts`).

## 5. The 22 points: cause, files, proof expected

Order of work: phases 1 to 5 of the mission. "Window" is `crates/ms-app/src`, "agents" is `crates/ms-agents/src`.

| # | Cause found | Where | Counts as done when |
| --- | --- | --- | --- |
| 22 | No way to leave an AI account. Antigravity offers `logout` (`agentCapabilities.auth`) and it is not used | agents `acp.rs`, `porte.rs`; window `modeles.rs`, `fenetre.rs` | leaving clears the choice, the session and the page; a fake AI in a test receives `logout`; an AI without it says how to do it |
| 2 | A conversation lives in memory only, emptied when a film opens (`fenetre.rs`, `ouvre`) | new `memoire.rs`; `discussion.rs` | written after each answer beside the data of the program, read again after a restart, a cut file is refused without losing the rest |
| 6 | Three pages remain on the web | window: voices, layouts, network; `ms-api`, `ms-runtime`, `portail/` | the three pages work in the window, `portail/` is gone, the pipeline is green |
| 20 | One film, one conversation, one connection for the whole window | `fenetre.rs`: a workspace for each film | two films open, each keeps its conversation and its AI at work while the other is shown |
| 4 | Two levels: read, or ask | agents `permis.rs`; `acp.rs`, `mains.rs` | table of tests: the usual path asks nothing, an install is noted, a deletion asks |
| 11 | Skills behind the program | `.agents/skills`, `skills-loader.ts` | they name the tools and pages that exist; `docs:check` passes |
| 16 | No rule and no tool | `discussion.rs`, `index.ts`, permissions | a script that draws outside the engine is stopped with the name of the tool to use, and noted |
| 17 | Text check only | `harnais.rs`, `mcp.rs`, `service.rs` | after a render or a 3D scene, pictures of the start, the middle and the end are looked at before the answer; an AI by key receives them |
| 15 | Render and tools of other sources are not in the conversation | `trace.rs`, `moteur.rs` | step, tool, time, progress of the render, tokens and cost seen live |
| 1 | FFmpeg started at each move, whole pictures read at each opening | `lecteur.rs`, `images.rs` | a move shows its picture in less than 100 ms once the film is prepared; small pictures kept |
| 10 | Film read again every half second; the window ignores the steps of the AI | `ecran.rs`, `moteur.rs` | a change written by an AI is seen in less than 200 ms, and the scene it touches is marked |
| 3 | Five keys, no redo | `ecran.rs`, new `touches.rs` | undo, redo, search, pages, zoom, full screen by keyboard; right click menu on scenes and films |
| 13 | MP4 of one size only; no GIF; 24 images per second forced outside the final quality | `queue.rs`, `render-artistique.mjs`, `rendu.rs` | GIF, MP4 and bundle from the window and from a tool, with progress, stop and errors |
| 9 | Click plays, nothing else | `ecran.rs` | zoom, move, full screen, safe area; editing unchanged |
| 5 | No attachment, no effort | `barre.rs`, agents | a dropped picture reaches the AI and the project; the effort offered is the one the AI says it has |
| 8 | No microphone | window `micro.rs`, `get-speech.mjs` | speech becomes text in the bar; no microphone, or a refusal, is said clearly |
| 14 | 29 AIs written in the program, no address of one's own, usage without time or project | `ias.rs`, `cles.rs`, `conso.rs`, `modeles.rs` | an address of one's own is added, tried and used; time, project and cost are shown |
| 21 | See section 2 | `service.rs` | a fake DeepSeek that refuses without `reasoning_content` accepts the second turn |
| 7, 19 | Never made: no page and no specification. `study_video` measures a local file only | new page; `study-video.mjs` | a link or a file gives rhythm, cuts, colours, movement and a brief usable in a project |
| 18 | Not named by the mission. Taken as the tool the test of phase 5 lacks: cutting out and reading a picture | new `study_picture` tool | outline, skeleton, mesh, palette and features of a real picture, looked at |
| 12 | Refusals without reason | `journal.rs`, `ms-metrics` | the journal names the code of each refusal, never the content |

## 6. Doubts left

1. #22 is cut in the middle of a sentence. Read as: leave an AI account cleanly.
2. #18 names no tool. The choice above is a deduction.
3. "Neon": taken as the Gemini Neon model.
4. No picture came with the request of phase 5. The test uses a painting in the public domain.
5. Downloading from any site (#7) and hearing speech (#8) need programs that are not in the package. They are fetched only after a yes.

## 7. Result, on 29 December 2026

`PASS`: the proof expected in section 5 exists. `PARTIAL`: works, one part of the proof is missing and named.
Machine of the trials: 2 cores, 8 GB. "Real AI": Antigravity with Gemini Hydrogen, in the window, on a copy of a film.

| # | Result | Proof |
| --- | --- | --- |
| 1 | PASS | A move shows its picture in 2 ms (measured; test `a_move_of_the_hand_shows_its_picture_at_once`, limit 100 ms) |
| 2 | PASS | Window closed then opened again: the conversation with the real AI was there and went on. `memoire.rs` |
| 3 | PASS | `raccourcis.rs`, `F1` lists them; menus seen on films and scenes |
| 4 | PASS | Table of tests in `permis.rs`: usual, noted, asked |
| 5 | PASS | A dropped picture copied to `medias/` and received by a fake service (`images: 1`); the effort is sent (`reasoning_effort`, test in `service.rs`) |
| 6 | PASS | `portail/` is gone; the three pages are `voix.rs`, `mises.rs`, `reseau.rs` |
| 7, 19 | PARTIAL | A file: five skills from a 60 s film in 104 s, with the real AI. A link to a site needs a program that is not in the package, not tried |
| 8 | PARTIAL | Recording, refusals and the offer to download are there. Real speech not tried: the listening program (69 MB) waits for a yes |
| 9 | PASS | Zoom, move, full screen, safe areas, seen in pictures; the editing code of the timeline is untouched |
| 10 | PARTIAL | The film is read again every 120 ms, and the scene touched is marked. The whole delay, from the AI to the screen, was not timed |
| 11 | PASS | Skills name the pages and tools that exist; `docs:check` and `check-docs-drift` pass |
| 12 | PASS | The journal of a session gives the code and the number of times, without the content (`ms-metrics/src/session.rs`) |
| 13 | PASS | GIF, MP4, zip, stop and error tried through `project_export`; GIF also by a click in the window |
| 14 | PASS | An address of one's own added, tried ("2 modèles", 0.6 s) and used with a fake service; usage by AI, model and project |
| 15 | PASS | Steps, tools, time and tokens seen live with the real AI |
| 16 | PASS | See below |
| 17 | PASS | The real AI changed one drawing, received 18 pictures of the six scenes 44 s later and judged them. This trial found a fault: a drawing changed without `film.json` was not looked at. Corrected (`library::written`, with its test) |
| 18 | PASS | `study_picture` on a real painting: 2.7 s, cut-out, mesh, skeleton and palette looked at |
| 20 | PASS | Two films open, one conversation each (`Espace` in `fenetre.rs`) |
| 21 | PASS | A fake DeepSeek that refuses without `reasoning_content` accepts the second turn |
| 22 | PASS | A fake AI receives `logout`. Never tried on the person's real account, on purpose |

### The test of phase 5

Picture: *The Fifer*, Manet, 1866, public domain. Everything went through the tools of the MCP server of Motion Studio, in its light mode: `project_create`, `get_skill`, `atelier_search`, `atelier_use`, `project_write`, `study_picture`, `project_preview`, `project_render`, `project_render_status`, `project_export`. The AI that called them was Claude Code, not an AI inside the window.

- **Six stages**, 15.8 s, each one a block of the timeline. Pictures of each stage looked at in the preview, in the finished video and in the GIF.
- **The painting is not drawn again**: the subject comes from `sujet.png`, its own pixels. Colours, shares and angles are measured. The scores of the boxes, the match and the threat belong to the staging.
- **No text over the face**, also during the zoom.
- **The loop**: the last picture differs from the first by 0.82 out of 255 on average, as much as between two neighbouring pictures of the same film (0.27 to 2.82).
- **Out**: GIF 540 × 960, 15 pictures a second, 237 pictures, 27.7 MB; MP4 1080 × 1920, 30 a second, 25.6 MB. Final render: a little under two minutes.
- **Outside the tools**: only the measurement of the loop and the contact sheets of the finished files, made to check, not to make.
- **What was missing and was added**: `study_picture`, a monospace typeface, and the method `mde/image-etudiee`.
