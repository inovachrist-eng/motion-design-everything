# MDE skills

Overview, comparison with other projects and measurements: [architecture/skills.md](architecture/skills.md).

## Where they are

Everything is in `.agents/skills`. The registry `.agents/skills/registry.json` gives the list, also read by the MCP (`list_skills`, `get_skill`).

| Skill | Role |
| --- | --- |
| `mde` | Make a film, from the idea to the MP4. The only skill to use for that |
| `artistique-sdk` | Old scene format, still useful for code and websites |
| `logiciel-motion-studio` | About the code of the software, not the films. Brings together five old small skills |

What the films teach does not go into a skill, but into the atelier (`atelier_*`): see `references/atelier.md` of the `mde` skill.

The MCP reads these moments in the chapters of `SKILL.md`, by their title. Renaming a chapter makes `skills-loader.test.ts` fail: this is intended.

A component is kept there with `reglages.json`, which describes each setting: the AI uses it from `film.mdsl` without reading its code. `references/moteurs.md` gives the commands and the sounds, to avoid digging through the engine.

Reference trial: `precis-03`, a film made with the MCP alone (`benchmarks/results/precis-v3.json`). A lesson from a trial is added in one line to the page concerned, like the one about crowds that are too dense in `film.md`.

## How an agent finds `mde`

| Agent | Way in |
| --- | --- |
| Agents that read `.agents/skills` | `.agents/skills/mde/SKILL.md`, the guide itself |
| Claude Code | `.claude/skills/mde/SKILL.md`, a pointer of a few lines |
| MCP client | The essentials arrive with `project_create`, the whole method with `get_skill("mde/methode")`; without asking for anything, the critique questions with `project_preview`, the delivery with the finished film. The rest through `get_skill("mde")` or `get_skill("mde/camera")` |
| Other AI | `llms.txt`, at the root |

Claude Code reads only `.claude/skills`: the pointer therefore remains necessary. It contains no rule, and a test checks that its description stays the same as the original's.

`.agents/skills` also contains `impeccable` and `media-use`, written by others (see [CREDITS.md](../CREDITS.md)).

## Writing rules

- `references/film.md` is enough for a short film: components, `film.mdsl`, custom drawing, commands. The other pages are opened for a precise need. The AI rereads everything it has opened at each step: one page too many is paid for twenty times.
- `SKILL.md` stays short; the detail goes in `references/`, read when needed.
- A method that serves one tool has its page, named by the answer of that tool: `video-filmee.md` for `project_prepare_video`, `image-etudiee.md` for `study_picture`. The AI opens it only when it holds the material.
- `references/film-mdsl.md` opens with "Start here": a film that compiles as it is and ten rules, so that a small model writes a correct `film.mdsl` at the first try. `references/film-mdsl-safety.md` teaches types and `extern`, and says that `film.promises.mdsl` is never written by the AI; each page stays under 9,000 characters. It then describes the language: its words in English (`scene`, `layer`, `object`, `let`, `template`, `for`…), and code written in the film as a block kept exactly. `film.mdsl` is the only source of a film; `film.json` is made by the program. `references/settings.md` is the dictionary of the settings, all in English, without any JSON to copy. The page also says that `project_write` gives, under `at`, the lines of `film.mdsl` where the render would refuse the film.
- Sound is three pages: `references/son.md` holds the rules (where a sound comes from, levels per destination, what `film.mdsl` accepts), `references/son-design.md` the pass done after the edit (list the moments, one sound per moment on its picture, a score before anyone listens, five moments to listen to), and `references/son-genres.md` the levels and habits of twelve kinds of film (`direction { genre }`, English-only names since 0.7.4). Plan of sound: `docs/son-0.7.1/PLAN.md`.
- `.agents/skills/artistique-sdk/SKILL.md` no longer documents a JSON film contract (`ArtistiqueVideoSpec`); films are written in `film.mdsl` via the `mde` skill.
- Links are relative, never to a disk. A test checks it.
- A rule is written in only one place.
- Since 0.7.6, `settings.md`, `son.md`, `showreel.md`, `film-mdsl.md`, `scene-3d.md`, and `scene-hdr.md` document canonical English names (sound IDs, Atelier aliases, `duration`/`beat`/`time`, WGSL `fn shape`/`fn shade`/`TAU`/`hash3`, and 3D `anchor`/`pivot`/`plane`/`holes`).
- Since 0.7.7 the sounds of the starting atelier have one id, in English (`son.md`), the pages give `film.mdsl` lines and never `imports.*` (`page.md`, `scene-3d.md`), and `film-mdsl.md` says that an unknown setting of `direction` is an error.
- After 0.7.7, the 26 starter Atelier components, 2 scripts (`drawing`, `rhythm`), 2 styles (`warm-night`, `morning-paper`), 22 prop keys, and 7 gesture values use canonical English names only; `ATELIER_COMPONENT_ALIASES`, `ATELIER_PROP_ALIASES`, `GESTURE_VALUE_ALIASES`, and Rust `alias_of` are removed, and `checkUses` reports explicit errors naming the canonical English equivalent for removed French names.
- `format.md` and `catalog.llm.md` are generated: `npm run docs:sync`.
- Since post-0.7.7 P0, WGSL custom swarm shaders are English-only (`fn shape`, `fn shade`/`fn light`, `TAU`, `hash3`): legacy French WGSL aliases (`fn forme`, `fn eclaire`, `TOUR`, `hasard3`) are removed from `crates/ms-scene` and rejected with suggestions pointing to the canonical English symbols, reflected in `references/ref-wgsl.md` and `references/scene-hdr.md`.
- `references/ref-mdsl.md`, `references/ref-scene-3d.md`, and `references/ref-wgsl.md` are generated from `crates/ms-mde-lang`, `schemas/mdsl-words.txt`, `crates/ms-scene`, and the WGSL shaders: `UPDATE_REFS=1 cargo test -p ms-scene --test reference` (verified in CI by `cargo test --locked -p ms-scene --test reference`; each reference stays under 9,000 bytes for `skill.test.ts` and is indexed in `SKILL.md`).
- `spin` (`toupie`) on `object` and `swarm` accepts either a scalar `f32` (deg/s around Y) or `[rx, ry, rz]` (deg/s around all 3 axes); documented in `scene-3d.md` and generated `ref-scene-3d.md`.
- Glass material/object `ior` defaults to `1.5` and clamps to `[1.0, 2.5]` with physical Fresnel/refraction tint response; generated `ref-scene-3d.md` documents it, and 3D frustum bounding-sphere culling uses all 6 normalized planes while never culling boundary-intersecting or zero/negative/non-finite radii.
- Scene/camera specs accept optional `mask_behind` (2D-over-3D depth-matte threshold via `depth_matte_visible`) and `shutter_angle` (`0.0..=360.0` deg, `0.0` disabled, converted via `motion_blur_shutter_factor` with fallback to legacy `flou_mouvement`); `group_draw_batches` deterministically groups identical mesh+material draws in first-occurrence order.
- Token-budget optimization (0.7.7): `SKILL.md` is tightened to `< 9,800` B (CI guard `< 10,200` B), `references/film-mdsl.md` is compacted well below `8,200` B while covering native 0.7.7 `ms-2d` `group`, `split`, `staggerSec`, `cornerRadius`, `d`, and `anim`; `references/scene-3d.md` documents `ior`, `maskBehind`, and `shutterAngle`; `references/moteurs.md` documents the `ms-2d` zero-Chromium fast-path, `preview_audio`, and `remux_audio`. `packages/mde-core/src/__tests__/skill.test.ts` permanently blocks removed legacy French Atelier IDs (`mot-qui-agit`, `grand-chiffre`, `tunnel-de-formes`, `sous-titres`, `mots-portes-par-la-voix`) from appearing as `use`/`layer` IDs in reference pages.
- All 0.7.7 2D & 3D primitives are now wired in `schemas/mdsl-words.txt` (regenerated into `references/ref-mdsl.md`, kept strictly under 9,000 bytes): `ior` (`object`/`material`), `maskBehind` (`mask_behind`) & `shutterAngle` (`shutter_angle`) (`scene-3d`/`scene-hdr`/`view`), `layer group` (`x`, `y`, `scale`, `rotate`, `opacity`, `from`, `to`, `staggerSec`→`stagger_sec`, `anim`, `children`), `text` (`split`, `staggerSec`, `anim`), `shape` (`cornerRadius`→`corner_radius`, `d`, `anim`), and `image` (`anim`); `scripts/render-artistique.mjs` maps all 2D primitives onto the zero-Chromium `ms-2d` fast-path.
- In `0.7.8`, `direction.stylePreset`, `text-overlay`, `scene-layout`, and `object` `autoUv` (`auto_uv`) are added to `schemas/mdsl-words.txt` and `references/film-mdsl.md`, and `references/ref-mdsl.md` / `references/ref-scene-3d.md` are regenerated (including `overlay_bridge` and optional `uv-atlas` / `crates/ms-uv-atlas`). Optional `[scene3d]` blocks `proof`, `procedural`, `physics`, `materialBsdf` (`material_bsdf`), and `hdrPost` (`hdr_post`) are also defined in `schemas/mdsl-words.txt` and compacted into `ref-mdsl.md` (kept strictly under 8,500 bytes).
