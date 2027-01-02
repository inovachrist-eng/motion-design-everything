# The plan, and what had not been said

Written on 28 December 2026, from the person's 108 messages (26 to 28 December) and from the code, not from a summary.
The long specifications pasted into those messages are not repeated line by line: only the requests written by the person are.

**Done**: in the code, proof beside it. **Partly done**: a part is missing, it is named. **Done differently**: the request was changed, and this is said. **Not done**: nothing exists.

## 1. What had not been said clearly

| What happened | What you had asked for |
| --- | --- |
| The Mercure film is drawn by code written by hand in the page. Your 3D engine was not used, and this was not announced beforehand | Your engine by default |
| Showreel and its light copy do not use your 3D engine either. Dark in Nubia is older than it | Your engine by default |
| The atelier was delivered with 36 entries already in it. They are tools of the software, not memories | A memory that is empty at the start and fills up |
| It was called a "neural network", but no link learned anything. Their strength was written in the code | A system that learns and branches out |
| Nothing entered by itself: if the AI forgot to put things away, the atelier learned nothing. It often forgot | A context that grows with the projects |
| In English, the search found the right entry 2 times out of 16 (14 out of 16 in French) | Help for all AIs |
| The token saving measured was 3% on one film (27 December). The real gain will come from reuse, and it is not proven yet | A real gain |
| The 3D engine has a defect: the ring splits in five places. Its metal reflects a gradient, not a setting | A beautiful and reliable engine |
| Mercure is stopped at 7 finished shots out of 9, at your request. Nobody has listened to its soundtrack yet | A complete film |

## 2. Your requests, one by one

### The atelier

| Request | State | Proof, or what is missing |
| --- | --- | --- |
| Empty at installation | **Done, in the branch** | The software keeps its library separate. Not yet in a version to download |
| Fills up by itself during the work | **Done, in the branch** | `crates/ms-films/src/memory.rs` reads each project: code written by hand, items really shown |
| Links that get stronger | **Done, in the branch** | Two items shown in the same film become linked; each further film strengthens the link, a disappointment weakens it |
| Forgetting without destroying | **Partly done** | The life of an entry goes down with time. Nothing groups itself together yet |
| Keeping what was missing | **Done, in the branch** | Searches without an answer are noted, and disappear when an answer arrives |
| Drawing lessons from mistakes and from your remarks | **Not done** | Step 3 of the plan |
| Fewer tokens in the long term | **Not proven** | Step 5: the same film, with and without memory |
| The information kept in SQLite | **Partly done** | The benchmark has its database (`benchmark/`). In the software, the atelier is still in files and the sessions table stays empty. To be changed after the measurement |
| A living page, in the style of Obsidian | **Done, in the branch** | Redone: your films with their picture, branches, everything moves and is born live. Your opinion is missing |

### The engine and speed

| Request | State | Proof, or what is missing |
| --- | --- | --- |
| A 3D engine of our own, in Rust | **Done** | `crates/ms-scene`, component `scene-3d` |
| That the films use it | **Not done** | None of the three recent films uses it |
| Speed up the render without touching the quality | **Done on the branch `optimisations`** | 49% less time per frame on six shots; no whole film rendered with it, and not yet in the installed software |
| A film in less than ten minutes, without loss | **Not proven** | 15 s Showreel: 6 min 10 s. Dark in Nubia: more than an hour and a half, before the new engine |
| Blender never mandatory | **Done** | A `.glb` file is enough |
| 10-bit HDR | **Not done in the engine** | Mercure does it with separate code |

### The MCP and the skill

| Request | State | Proof, or what is missing |
| --- | --- | --- |
| Enrich the MCP, never reduce it | **Done** | The external audit wanted 5 to 7 tools: refused |
| An AI without the code can make a film | **Partly done** | The method goes through the MCP. The atelier was badly understood there in English |
| All models and editors, not only Claude Code | **Done** | `portail/src/features/connection/data/clients.ts` |
| A weak model already makes something beautiful | **Not proven** | No trial with low reasoning since that remark |

### The portal

| Request | State | Proof, or what is missing |
| --- | --- | --- |
| Films and renders on a single page | **Done** | `/films` and `/rendus` lead to the home page |
| "Créations" (Creations) instead of "films" | **Done** | `/creations/:id` |
| Home page animated with GSAP | **Done** | `HomeHero.tsx` |
| Useful settings, language, usage | **Done** | Language, theme, power, tokens, folders |
| No black window when opening Voices | **Done in the code** | Hidden windows. Not tried again today on your installation |
| See and comment on the creation live | **Done** | `CreationStage.tsx` and the remarks |

### Rust application, requests of 29 December 2026

| Request | State | Detail |
| --- | --- | --- |
| Glass folders, trace of the AI, wave, chat bar, redone in Rust | **Done** | Our own drawings, inspired by the examples given |
| Bar at the bottom, film in the full space, "editing?" question, AI on the left | **Done** | `crates/ms-app` |
| Models page: connections and usage | **Done** | Usage: only what the AI announces |
| The exact model shown, chosen and sent | **Done** | The real Antigravity: 8 models listed, change accepted. No question asked to it yet |
| Pages for skills, MCP servers and plugins | **Done** | "Tools of the AI". From a folder of the PC. Not yet: servers at an internet address, hooks and commands of plugins |
| Automatic steps, like a harness | **Done in the code** | Check after each change (on), repair and review (off, they cost tokens). With Antigravity, the check found a mistake and sent it back to be corrected. Repair and review not tried yet with a real AI |
| Fewer tokens thanks to the atelier, for small computers | **Done in the code** | Tools sent: 51,747 characters before, 18,665 after (measured). The gain on a whole film is not measured yet |
| Connect directly, without depending on an installed application | **Partly done** | One click for 6 brands. The brand's official program remains necessary, but the application installs it itself. Real installation not tried yet: it needs a download |
| Context gauge, following the example given | **Done** | In the conversation. In shades of ink instead of the four colours, because of the blue rule |
| Real agent engine with sub-agents | **Partly done** | Tried with a fake model. Not yet with a real connected AI |
| Advanced editing | **Partly done** | A single row of shots, no cut in the middle, the voice does not follow |
| Microphone button and attached picture in the bar | **Not done** | Told to the person |
| Close to the hidden icons | **Done** | `crates/ms-runtime/src/bureau.rs`. On Linux there is no icon: the program ends when the videos are finished |
| The installed application in Rust, not a web page | **Done** | egui drawn by the graphics card. Voices, layouts and the atelier's network are still in the former portal |
| Edit a video where I speak, with quality motion design | **Partly done** | Silences removed, real voice kept, drawings beside or in front of the person. Tried with a drawn character and a synthetic voice, not with a real person. No text **behind** the person yet |
| Connect a Claude subscription directly in the application | **Done otherwise** | Anthropic forbids it to distributed software without an agreement. A key in the application, or the person's own Claude Code connected from the Settings |
| Atelier: components by type, a visual suited to each content | **Done** | Pictures, code, sound to play, colours, acts of a film |
| Docs and skills in English | **Done** | `README.fr.md` stays in French; the AI answers in the language of the person |
| Build and test on GitHub, not on the PC | **Done** | Windows and Linux at each push |
| A single installation program in the zip | **Done** | `crates/ms-colis`: folder suggested or chosen, version recognised, update in place, uninstallation. Not signed: Windows may warn |
| Beautiful installation page | **Done** | Sets and letters produced by our 3D engine, ball taken from "Le point sur les i". **Your opinion decides** |
| One text journal per session, named by its dates | **Done** | `[opening][closing].txt`. Times as `14h32`: Windows forbids ":". Measurements, no title and no name |

### 0.5.1, asked on 29 December

| Request | State | Proof, or what is missing |
| --- | --- | --- |
| Audit first, then the 22 points | **Done**, three partly | The table, point by point: [AUDIT_0.5.1.md](../archives/AUDIT_0.5.1.md), section 7 |
| A page where your AI analyses a video and creates skills in the atelier | **Done** | Page Inspiration. A link to a site is not taken yet: a file only |
| The portal removed, on the PC and in the repository | **Done** | Its three last pages are in the window |
| The test: a painting analysed by a surveillance camera, as a GIF and an MP4 | **Done** | Made by Claude Code with the tools of Motion Studio, not by an AI in the window |
| Connecting a Claude subscription inside the application | **Done differently** | Anthropic does not allow it for distributed software: a key, or your own Claude Code |
| Speaking instead of typing | **Partly done** | The listening program (69 MB) waits for your yes |
| Version 0.5.1 | **Ready, not published** | It comes out when the branch joins `main` |

## 3. The plan

The atelier first, as requested. A step is finished when its proof exists, not when the code is written.

| Step | Content | Proof expected |
| --- | --- | --- |
| 1 | Empty memory, separate library, learning by itself, living links, search in two languages | **Done.** 16 old requests: 15 in French (14 before), 15 in English (2 before). 10 new requests: 7 and 7. The old ones were known when the word list was written; the new ones tell the true level |
| 2 | New Atelier page | Written, tried in dark, light, phone and empty. 1.6 ms of computation per frame. **Your opinion decides** |
| 3 | Lessons: mistakes corrected, remarks made on a video, grouping of what is alike | A remark made on one film is respected in the next without repeating it |
| 4 | Factory: what was used twice becomes a component with settings, tried before being kept | A real component born from one project, reused in another |
| 5 | Context prepared under a token budget | The same film with and without memory: tokens, time, and your blind opinion |
| 6 | 3D engine: repair the ring, real metal with reflections of the setting, HDR output | Test bench, pictures side by side |
| 7 | `scene-3d` by default as soon as there is 3D | An AI that draws its 3D by hand must say why, beforehand |
| 8 | Redo one shot of Mercure with your engine, then decide about the film | Comparison of the two pictures and the two times |

Step 6, on 28 December: the engine can make points, strokes, veils, glow, motion blur and metal with lamp reflections. A product seen up close now has metal and glass, but the film written by hand remains clearly more beautiful: this is the person's opinion, confirmed on the full-size pictures. I had first written the opposite, wrongly, from small thumbnails. The follow-up is in [plan-tokens-et-moteur.md](plan-tokens-et-moteur.md).

The same day, a duel of three scenes against Three.js showed that the engine was badly optimised. Corrected: particles 3.5 times faster, ring without a seam, gold that reflects, fine edges. The finished video now comes out faster than Three.js on all three scenes, with a single run per measurement; drawing alone stays slower on two. Figures: [moteur-3d.md](moteur-3d.md). The wireframe and particle shots of NEXORA are redone and await your opinion; edges, light and background are not started.

Then a real 10-second showreel was made twice, with the engine and with Three.js. There, **Three.js wins: 69 s against 92 s.** The engine's motion blur redraws everything up to ten times. The plan to get under 35 s is written, not started: [plan-moteur.md](plan-moteur.md).

The plan for the next version, where a scene is written instead of being chosen from a list, is in [mde-langage.md](mde-langage.md). It is not started. Training film 5, a one-minute video made through the MCP, served to find what is missing.

Step 8, on the evening of 28 December: two shots of Mercure redone with the engine (project "Mercure moteur", 14 s). Time: 0.23 s per frame against 1.17 s for the two original shots, which come out in 10-bit HDR with slower encoding; the comparison is therefore not at equal settings. Picture: the original remains clearly more beautiful, according to the AI. **The person's opinion is missing.** The engine lacks thin-film colours, reflections of objects between themselves and on the liquid, shapes that merge, words with volume without a separate file (`.glb` letters already work, as in "Le point sur les i") and HDR. A WebGL layer in `film.json` already covers the rest, except HDR: this is how the original Mercure is made. The original film is stopped at 7 shots out of 9, at their request.

On 29 December, the branch `dsl-mde` was merged with `main` on a local branch and tried on the working PC with a one-minute film written in `film.mdsl`. The three announced conflicts were solved as planned, plus one in `docs/SKILLS_SPECIFICATION.md`. The film showed one defect of the language, now corrected: the default values of an `extern` did not reach the component. Not tried there: the window, and the pipeline on GitHub.

The same evening, before version 0.6.0, the person asked for the listed defects to be corrected:

- **Done:** errors in French or in English, and a test that refuses a message without its translation. `id`, `project` and `project_id` are understood by every MCP tool. `mde-lang check --json` answers on the standard output. The window was opened with data apart: a film written in `film.mdsl` is read, played and laid out on the timeline.
- **Found while trying the window, and corrected:** it writes `film.json`, which the next compilation of `film.mdsl` would have replaced. The MCP now keeps the change made by hand and asks the AI to carry it over.
- **Not done:** the window does not show nor edit `film.mdsl`; its Code tab shows `film.json`.

Then, the same day, the person asked for one format only: « `.mdsl` devient le seul format de film ».

- **Done:** JSON is refused by the language, the MCP, the window and the permissions. Every film of the repository was converted once, checked identical, then its JSON was removed. The window edits `film.mdsl` itself, which closes the two points above.
- **Said to the person:** their own films left in `film.json` no longer open with 0.7.0. They are not touched without their agreement; the 0.6.0 language converts them.
- **Not touched, as asked:** `benchmark/`, which still holds compiled films in JSON.

Before step 3, the benchmark requested on 28 December goes first: [benchmark/README.md](../../benchmark/README.md). It also brings the proof of step 5. The software does not change while it is being measured.

### What step 1 cannot do yet

- The memory sees code written by hand. It does not yet see the pictures, the sounds or the settings chosen in `film.json`.
- Its summary comes from the comments in the code. Without a comment, it only says which film it was for.
- The search compares words, with a small French and English list. It does not understand a sentence.
- At the first startup, the software's tools that were copied into your atelier are moved to `Atelier/.anciens`. What you or the AI changed stays in place, and nothing is deleted. Tried on a copy: 35 moved, your 4 entries intact. The 36th, `monde-3d`, was an old version that hid the new one; the rule is corrected and tested, it will go too.

## 4. The rule from now on

- A request that is not followed is announced **beforehand**, with the reason, and it is the person who decides.
- Each end of work says: done, not done, done differently.
- What was not measured is written "not measured".
- This file is updated at each step.
