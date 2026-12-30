# Credits

We are in the age of AI. Motion Design Everything (MDE) did not come from nothing: it was built with AIs, with free software, and by drawing on other people's work. This page says what comes from where.

A name listed here does not mean that its author supports MDE or takes part in it.

## The AIs that helped

| AI | Made by |
| --- | --- |
| [Claude](https://claude.com) (with Claude Code) | Anthropic |
| [ChatGPT](https://chatgpt.com) | OpenAI |
| [DeepSeek](https://www.deepseek.com) | DeepSeek |
| [Antigravity](https://antigravity.google) | Google |

The direction, the choices and the validation come from the author of the project, [inovachrist-eng](https://github.com/inovachrist-eng).

## What is copied in this repository

These files were written by others. They keep their original licence.

| What | Where | Licence |
| --- | --- | --- |
| [HyperFrames](https://github.com/heygen-com/hyperframes) (HeyGen): skill about media | `.agents/skills/media-use` | [Apache-2.0](licenses/hyperframes-LICENSE.txt) |
| [Impeccable](https://github.com/pbakaus/impeccable) (pbakaus): design skill | `.agents/skills/impeccable` | [Apache-2.0](licenses/impeccable-LICENSE.txt), [notice](licenses/impeccable-NOTICE.md) |
| Pixabay sound effects, taken from the skill above. Not in the software to download, which computes its own | `packages/mde-render/sfx` | [Pixabay](packages/mde-render/sfx/CREDITS.md) |
| Two shots of the video "Le point sur les i": a kite (Rajeev) and a party (Mikhail), from Pexels | `docs/guide-visuel/le-point-sur-les-i.mp4` | [Pexels](https://www.pexels.com/license/) |
| The painting of the video "Caret": Édouard Manet, *The Fifer*, 1866 | `docs/guide-visuel/caret.mp4`, `examples/caret/mdsl/medias/fifre` | Public domain |
| EB Garamond font | `packages/mde-stage/fonts` | [OFL](packages/mde-stage/fonts/OFL-eb-garamond.txt) |
| Inter font | `packages/mde-stage/fonts` | [OFL](packages/mde-stage/fonts/OFL-inter.txt) |
| Bricolage Grotesque font (`affiche.woff2`) | `packages/atelier-depart/scripts/polices` | [OFL](packages/atelier-depart/scripts/polices/OFL-affiche.txt) |

## The projects whose ideas we reused

We studied these projects before writing our own version. The detail is in [the research on external engines](docs/archives/recherche/external-motion-engines/README.md).

| Project | What it taught us | Licence |
| --- | --- | --- |
| [HyperFrames](https://github.com/heygen-com/hyperframes) | Skills loaded little by little by the AI, and review ideas: describe the picture as a stranger would, rank the defects | Apache-2.0 |
| [givemotion](https://github.com/givemotion/givemotion) | The `llms.txt` file, which introduces the engine to an AI | MIT |
| [MotionCraft](https://github.com/ahmdd4vd/MotionCraft) | Skills split by trade | MIT |
| [MotionForge](https://github.com/aykutucesai/motionforge) | The contact sheet and the warning about text that is too dense | MIT |
| [ft-motion](https://github.com/imserhatdemir/ft-motion) | The contact sheet and computed movements | MIT |
| [Genmotion](https://github.com/Afnanksalal/genmotion) | Reproducible springs, colours and noise | MIT |
| [Impeccable](https://github.com/pbakaus/impeccable) | High standards of visual finish, looking beyond the cliché, making things stronger without adding effects | Apache-2.0 |
| [Taste Skill](https://github.com/Leonxlnx/taste-skill) | Finishing a drawing, the strong moment drawn from a fact, the writing tics of AIs | MIT |
| [skill-motion-graphic](https://github.com/hculap/skill-motion-graphic) | The scored critique, with a rule for stopping | MIT |
| [motion-design-skills](https://github.com/iart-ai/motion-design-skills) (iart-ai) | One language of movement per film | MIT |
| [motion-design-skills](https://github.com/iamsaipreetham/motion-design-skills) (iamsaipreetham) | Recipes by type of film, the table of defects | MIT |

We also studied [Motion-graphics-skill](https://github.com/mattypark/Motion-graphics-skill), [Motion Anything](https://github.com/nexu-io/motion-anything), [Lumina](https://github.com/lumina-rs/lumina), [Motion Lab](https://github.com/berlinify/motion-lab) and [Marketing Videos](https://github.com/sub-level/marketing-videos). [Remotion](https://www.remotion.dev) counted in the first plans of the project, without being used by the engine.

## The languages that inspired the MDE format

- **[Rust](https://www.rust-lang.org)**: every object has an owner and a lifetime. In MDE, nothing stays on screen without a reason.
- **[TypeScript](https://www.typescriptlang.org)**: strict types, to refuse an error before the render.

## The styles that inspired us

- The documentaries and explainers of **Arte**, **Vox** and **Kurzgesagt**.
- The *Magic Move* effect of Apple's **Keynote**.

## The technologies used

**Languages:** Rust, TypeScript, JavaScript, Python, HTML, CSS and SQL.

**Picture and animation**

| Technology | Licence |
| --- | --- |
| [Chrome](https://www.google.com/chrome/), which draws every frame | Google software |
| [Playwright](https://playwright.dev) | Apache-2.0 |
| [FFmpeg](https://ffmpeg.org) | LGPL or GPL, depending on the installed version |
| [GSAP](https://gsap.com) | [GSAP licence, free of charge](https://gsap.com/standard-license) |
| [Three.js](https://threejs.org) | MIT |
| [Motion](https://github.com/motiondivision/motion) | MIT |
| [Rive](https://rive.app) | MIT |
| [lottie-react](https://lottiereact.com) | MIT |
| [Tailwind CSS](https://tailwindcss.com) | MIT |
| [Lucide](https://lucide.dev) | ISC |
| [Simple Icons](https://simpleicons.org) | CC0-1.0 |
| [Shiki](https://github.com/shikijs/shiki) | MIT |

**Voice**

| Technology | Licence |
| --- | --- |
| [MsEdgeTTS](https://github.com/Migushthe2nd/MsEdgeTTS), with the voices of Microsoft Edge | MIT |
| [faster-whisper](https://github.com/SYSTRAN/faster-whisper) (SYSTRAN), with OpenAI's Whisper model | MIT |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp), with OpenAI's Whisper model. Downloaded only if the person asks for it | MIT |

**Interface and tools**

| Technology | Licence |
| --- | --- |
| [React](https://react.dev) and [React Router](https://github.com/remix-run/react-router) | MIT |
| [Vite](https://vite.dev), [Vitest](https://vitest.dev), [esbuild](https://github.com/evanw/esbuild), [ESLint](https://eslint.org) | MIT |
| [Zod](https://zod.dev) | MIT |
| [Model Context Protocol SDK](https://modelcontextprotocol.io) | MIT |
| [Node.js](https://nodejs.org) and [SQLite](https://sqlite.org) | See their sites |

**Desktop application**

| Technology | Licence |
| --- | --- |
| [egui](https://github.com/emilk/egui) and [wgpu](https://github.com/gfx-rs/wgpu) | MIT or Apache 2.0 |
| [ureq](https://github.com/algesten/ureq), [flate2](https://github.com/rust-lang/flate2-rs), [tar](https://github.com/alexcrichton/tar-rs) and [base64](https://github.com/marshallpierce/rust-base64) | MIT or Apache 2.0 |
| [windows-rs](https://github.com/microsoft/windows-rs), [zstd-rs](https://github.com/gyscos/zstd-rs) and [winresource](https://github.com/BenjaminRi/winresource), for the installer | MIT or Apache 2.0, BSD 3-Clause, MIT |
| [self-replace](https://github.com/mitsuhiko/self-replace), for uninstalling | Apache 2.0 |
| [Bricolage Grotesque](https://github.com/ateliertriay/bricolage), the lettering of the installation page | SIL OFL 1.1 |
| [Instrument Sans](https://github.com/Instrument/instrument-sans), the font for words | SIL OFL 1.1 |
| [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono), the font for code | SIL OFL 1.1 |
| [Lucide](https://lucide.dev), the icons | ISC |

**On the Rust side:** Tokio, Axum, Tower, SQLx, Serde, tracing, sysinfo, tray-icon and windows-sys. The full list is in [Cargo.toml](Cargo.toml).

## The pictures in the films

The photos come from [Wikimedia Commons](https://commons.wikimedia.org) and the videos from [Pexels](https://www.pexels.com). The credit of each picture is shown in the film.

## Is someone missing?

If your work helped us and your name is not here, [open an issue](https://github.com/inovachrist-eng/motion-design-everything/issues). We will add it.
