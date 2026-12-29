# Crédits

Nous sommes à l'ère de l'IA. Motion Design Everything (MDE) n'est pas né de rien : il a été construit avec des IA, avec des logiciels libres, et en s'inspirant du travail d'autres personnes. Cette page dit ce qui vient d'où.

Un nom cité ici ne veut pas dire que son auteur soutient MDE ou y participe.

## Les IA qui ont aidé

| IA | Créée par |
| --- | --- |
| [Claude](https://claude.com) (avec Claude Code) | Anthropic |
| [ChatGPT](https://chatgpt.com) | OpenAI |
| [DeepSeek](https://www.deepseek.com) | DeepSeek |
| [Antigravity](https://antigravity.google) | Google |

La direction, les choix et la validation viennent de l'auteur du projet, [inovachrist-eng](https://github.com/inovachrist-eng).

## Ce qui est copié dans ce dépôt

Ces fichiers ont été écrits par d'autres. Ils gardent leur licence d'origine.

| Quoi | Où | Licence |
| --- | --- | --- |
| [HyperFrames](https://github.com/heygen-com/hyperframes) (HeyGen) : compétence sur les médias | `.agents/skills/media-use` | [Apache-2.0](licenses/hyperframes-LICENSE.txt) |
| [Impeccable](https://github.com/pbakaus/impeccable) (pbakaus) : compétence de design | `.agents/skills/impeccable` | [Apache-2.0](licenses/impeccable-LICENSE.txt), [notice](licenses/impeccable-NOTICE.md) |
| Bruitages Pixabay, repris du skill ci-dessus. Absents du logiciel à télécharger, qui calcule les siens | `packages/mde-render/sfx` | [Pixabay](packages/mde-render/sfx/CREDITS.md) |
| Deux plans de la vidéo « Le point sur les i » : un cerf-volant (Rajeev) et une fête (Mikhail), sur Pexels | `docs/guide-visuel/le-point-sur-les-i.mp4` | [Pexels](https://www.pexels.com/license/) |
| Police EB Garamond | `packages/mde-stage/fonts` | [OFL](packages/mde-stage/fonts/OFL-eb-garamond.txt) |
| Police Inter | `packages/mde-stage/fonts` | [OFL](packages/mde-stage/fonts/OFL-inter.txt) |
| Police Bricolage Grotesque (`affiche.woff2`) | `packages/atelier-depart/scripts/polices` | [OFL](packages/atelier-depart/scripts/polices/OFL-affiche.txt) |

## Les projets dont nous avons repris des idées

Nous avons étudié ces projets avant d'écrire notre propre version. Le détail est dans [la recherche sur les moteurs externes](docs/archives/recherche/external-motion-engines/README.md).

| Projet | Ce qu'il nous a appris | Licence |
| --- | --- | --- |
| [HyperFrames](https://github.com/heygen-com/hyperframes) | Des compétences chargées petit à petit par l’IA, et des idées de relecture : décrire l’image comme un inconnu, classer les défauts | Apache-2.0 |
| [givemotion](https://github.com/givemotion/givemotion) | Le fichier `llms.txt`, qui présente le moteur à une IA | MIT |
| [MotionCraft](https://github.com/ahmdd4vd/MotionCraft) | Des compétences découpées par métier | MIT |
| [MotionForge](https://github.com/aykutucesai/motionforge) | La planche-contact et l'alerte sur les textes trop denses | MIT |
| [ft-motion](https://github.com/imserhatdemir/ft-motion) | La planche-contact et les mouvements calculés | MIT |
| [Genmotion](https://github.com/Afnanksalal/genmotion) | Les ressorts, les couleurs et le bruit reproductibles | MIT |
| [Impeccable](https://github.com/pbakaus/impeccable) | L'exigence de finition visuelle, chercher hors du cliché, rendre plus fort sans ajouter d'effets | Apache-2.0 |
| [Taste Skill](https://github.com/Leonxlnx/taste-skill) | Finir un dessin, le moment fort tiré d'un fait, les tics d'écriture des IA | MIT |
| [skill-motion-graphic](https://github.com/hculap/skill-motion-graphic) | La critique notée, avec une règle pour s'arrêter | MIT |
| [motion-design-skills](https://github.com/iart-ai/motion-design-skills) (iart-ai) | Un langage de mouvement par film | MIT |
| [motion-design-skills](https://github.com/iamsaipreetham/motion-design-skills) (iamsaipreetham) | Des recettes par type de film, le tableau des défauts | MIT |

Nous avons aussi étudié [Motion-graphics-skill](https://github.com/mattypark/Motion-graphics-skill), [Motion Anything](https://github.com/nexu-io/motion-anything), [Lumina](https://github.com/lumina-rs/lumina), [Motion Lab](https://github.com/berlinify/motion-lab) et [Marketing Videos](https://github.com/sub-level/marketing-videos). [Remotion](https://www.remotion.dev) a compté dans les premiers plans du projet, sans être utilisé par le moteur.

## Les langages qui ont inspiré le format MDE

- **[Rust](https://www.rust-lang.org)** : chaque objet a un propriétaire et une durée de vie. Dans MDE, rien ne reste à l'écran sans raison.
- **[TypeScript](https://www.typescriptlang.org)** : des types stricts, pour refuser une erreur avant le rendu.

## Les styles qui nous ont inspirés

- Les documentaires et explications d'**Arte**, de **Vox** et de **Kurzgesagt**.
- L'effet *Magic Move* de **Keynote**, d'Apple.

## Les technologies utilisées

**Langages :** Rust, TypeScript, JavaScript, Python, HTML, CSS et SQL.

**Image et animation**

| Technologie | Licence |
| --- | --- |
| [Chrome](https://www.google.com/chrome/), qui dessine chaque image | Logiciel de Google |
| [Playwright](https://playwright.dev) | Apache-2.0 |
| [FFmpeg](https://ffmpeg.org) | LGPL ou GPL, selon la version installée |
| [GSAP](https://gsap.com) | [Licence GSAP, gratuite](https://gsap.com/standard-license) |
| [Three.js](https://threejs.org) | MIT |
| [Motion](https://github.com/motiondivision/motion) | MIT |
| [Rive](https://rive.app) | MIT |
| [lottie-react](https://lottiereact.com) | MIT |
| [Tailwind CSS](https://tailwindcss.com) | MIT |
| [Lucide](https://lucide.dev) | ISC |
| [Simple Icons](https://simpleicons.org) | CC0-1.0 |
| [Shiki](https://github.com/shikijs/shiki) | MIT |

**Voix**

| Technologie | Licence |
| --- | --- |
| [MsEdgeTTS](https://github.com/Migushthe2nd/MsEdgeTTS), avec les voix de Microsoft Edge | MIT |
| [faster-whisper](https://github.com/SYSTRAN/faster-whisper) (SYSTRAN), avec le modèle Whisper d'OpenAI | MIT |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp), avec le modèle Whisper d'OpenAI. Téléchargé seulement si la personne le demande | MIT |

**Interface et outils**

| Technologie | Licence |
| --- | --- |
| [React](https://react.dev) et [React Router](https://github.com/remix-run/react-router) | MIT |
| [Vite](https://vite.dev), [Vitest](https://vitest.dev), [esbuild](https://github.com/evanw/esbuild), [ESLint](https://eslint.org) | MIT |
| [Zod](https://zod.dev) | MIT |
| [SDK du Model Context Protocol](https://modelcontextprotocol.io) | MIT |
| [Node.js](https://nodejs.org) et [SQLite](https://sqlite.org) | Voir leurs sites |

**Application de bureau**

| Technologie | Licence |
| --- | --- |
| [egui](https://github.com/emilk/egui) et [wgpu](https://github.com/gfx-rs/wgpu) | MIT ou Apache 2.0 |
| [ureq](https://github.com/algesten/ureq), [flate2](https://github.com/rust-lang/flate2-rs), [tar](https://github.com/alexcrichton/tar-rs) et [base64](https://github.com/marshallpierce/rust-base64) | MIT ou Apache 2.0 |
| [windows-rs](https://github.com/microsoft/windows-rs), [zstd-rs](https://github.com/gyscos/zstd-rs) et [winresource](https://github.com/BenjaminRi/winresource), pour l'installeur | MIT ou Apache 2.0, BSD 3 clauses, MIT |
| [self-replace](https://github.com/mitsuhiko/self-replace), pour la désinstallation | Apache 2.0 |
| [Bricolage Grotesque](https://github.com/ateliertriay/bricolage), les lettres de la page d'installation | SIL OFL 1.1 |
| [Instrument Sans](https://github.com/Instrument/instrument-sans), la police des mots | SIL OFL 1.1 |
| [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono), la police du code | SIL OFL 1.1 |
| [Lucide](https://lucide.dev), les icônes | ISC |

**Côté Rust :** Tokio, Axum, Tower, SQLx, Serde, tracing, sysinfo, tray-icon et windows-sys. La liste complète est dans [Cargo.toml](Cargo.toml).

## Les images des films

Les photos viennent de [Wikimedia Commons](https://commons.wikimedia.org) et les vidéos de [Pexels](https://www.pexels.com). Le crédit de chaque image s'affiche dans le film.

## Il manque quelqu'un ?

Si ton travail nous a servi et que ton nom n'est pas ici, [ouvre un signalement](https://github.com/inovachrist-eng/motion-design-everything/issues). Nous l'ajouterons.
