**Français** · [English](README.md)

# Motion Design Everything (MDE)

**Tu décris une vidéo. Ton IA l'écrit. MDE la dessine, l'anime et te donne le MP4.**

Libre et gratuit, pour Windows et Linux. Tout tourne sur ton ordinateur, sur `127.0.0.1`.

<p align="center"><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/previous-vs-current.mp4"><img src="docs/guide-visuel/previous-vs-current.webp" width="100%" alt="Previous Version vs Current Version : présentation en anglais de 1 minute comparant MDE v0.7.5 au moteur Rust v0.7.6"></a></p>

<p align="center"><b><a href="docs/guide-visuel/previous-vs-current.mp4">▶ Voir Previous Version vs Current Version, avec le son</a></b> (1 minute, en anglais)</p>

<p align="center"><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/caret.mp4"><img src="docs/guide-visuel/caret.webp" width="100%" alt="Caret : un curseur de texte bleu tape une ligne, devient un objet en 3D, tombe avec quatre-vingts dominos, se change en 200 000 points de lumière et traverse huit lieux"></a></p>

<p align="center"><b><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/caret.mp4">▶ Voir « Caret », avec le son</a></b> (1 minute)</p>

<p align="center">
  <a href="#pourquoi-mde--moteur-précédent-vs-implémentation-rust">Pourquoi MDE</a> ·
  <a href="#démarrer-en-quatre-étapes">Démarrer</a> ·
  <a href="#le-langage-mde--filmmdsl">Le langage MDE</a> ·
  <a href="#un-atelier-pour-lia-de-ton-choix">Ton IA</a> ·
  <a href="#mde-est-aussi-un-serveur-mcp">MCP</a> ·
  <a href="#travailler-sur-mde">Contribuer</a> ·
  <a href="#documentation">Docs</a>
</p>

## Pourquoi MDE : moteur précédent vs implémentation Rust

MDE est conçu pour tourner vite sur un ordinateur modeste, sans ferme de rendu distante. Le passage des chemins critiques des scripts navigateur/CLI vers des crates pur Rust (`ms-2d`, `ms-audio`, `ms-scene`, `ms-mde-lang`) réduit fortement le temps de rendu, la RAM et les tokens envoyés à l’IA, tout en gardant l’exécution en local sur `127.0.0.1`.

### Architecture : moteur précédent (`v0.7.5`) vs implémentation Rust (`v0.7.6`)

| Brique | Moteur précédent (`v0.7.5`) | Implémentation Rust (`v0.7.6`) |
| --- | --- | --- |
| **2D & typographie** | Chromium headless + Playwright + React/Canvas2D + readback PNG | **`ms-2d`** : `vello_cpu 0.4` + `kurbo` + `peniko` + `harfrust 0.15` (flux RGBA brut, **0 Chromium** pour les calques natifs `text`/`shape`/`mask`) |
| **Analyse audio & FFT** | FFmpeg CLI multi-passes + barres sinusoïdales simulées | **`ms-audio`** : `symphonia 0.5` + `realfft 3.5` + `ebur128 0.1` (**0 dépendance C**, vraie FFT 64 bandes via `analyze_fft` et WGSL `audio_fft(bin)`) |
| **Mastering audio** | `loudnorm` 1 passe (`+4,1 dBTP` / crash si `measured_I > 0`) | **`ms-audio` + `rubato 0.16`** : limiteur brickwall true-peak **oversamplé 4×** (`48 → 192 → 48 kHz`) + fade-out exponentiel |
| **Moteur 3D (`wgpu`)** | Pivots figés sur `grounded false`, verre non trié, sans percentiles | **`ms-scene`** : `anchor center`, `pivot`, biseaux `boite`, `polygon` `plane xy` + `holes`, tri du verre, roll-off HDR + ACES Filmic, `<output>.metrics.json` (`P50/P95/P99`) |
| **Langage de film** | JSON verbeux | **`ms-mde-lang`** : `film.mdsl` anglais uniquement, `default object`, unités `b`/`beat`, raccourci `shape ./shader.wgsl`, erreurs bilingues à la ligne |
| **Application bureau** | Tiroir fixe, barre détachée en bas, couches sombres plates | **`ms-app` (`egui`/`wgpu`)** : sidebar IA à gauche redimensionnable, élévation sombre monotone (`#141416 → #32323b`), aperçu adaptatif `Proxy/HD`, catalogue plugins SHA-256 |

### Benchmarks mesurés (`Windows 11 · Intel i5-7300U 2c/4t · 8 Go RAM · --release`)

| Benchmark | Avant (`v0.7.5`) | Actuel Rust (`v0.7.6`) | Gain mesuré |
| --- | ---: | ---: | --- |
| **600f `1920×1080 @ 60 fps` 2D MP4** | `134,0 s` (`224 ms/f`, Chromium) | **`11,95 s`** (`15,37 ms/f` moy, `14,86` P50) | **`11,2×` plus rapide** (`-91,1 %`, `0` Chromium) |
| **Rendu pur 2D (`--out rien`, 1080p)** | N/D | **`9,19 ms/f` moy** (`7,77 ms` P50) | **`108+ FPS`** CPU pur Rust |
| **Analyse audio 60 s WAV (LUFS + TP + hits)** | `669–1 170 ms` (FFmpeg CLI) | **`162,9 ms` interne** (`220 ms` wall) | **`3,0×–5,3×` plus rapide** |
| **Vraie FFT 64 bandes sur 60 s (`1 800 f`)** | Absent | **`22,1 ms` interne** (`86,3 ms` wall) | Réactivité temps réel WGSL/2D |
| **Audio chaud saturé → AAC 192k MP4** | `+4,1 dBTP` / crash `loudnorm` | **`-16,13 LUFS / -16,74 dBTP`** | `0` crash, `0` coupure sèche |
| **Concat 4×2s 720p30 (tous `cut`)** | `4 453 ms` (ré-encodage) | **`512 ms`** (demuxer `-c copy`) | **`8,7×` plus rapide** (`-88,9 %` RAM) |
| **Taille du film (`Caret`, 1 min)** | `46 174` signes (JSON) | **`7 137` signes** (`film.mdsl`) | **`-85 %`** de caractères |
| **4 outils MCP optimisés** | `40 126 B` | **`7 773 B`** | **`-80,6 %`** (dédup + batch + compact) |

> [!NOTE]
> Les 26 composants `.tsx` existants de l’atelier restent compatibles à côté des calques natifs `ms-2d`. Le mux vidéo H.264/AAC conserve `ffmpeg.exe` en pipe raw / `-c copy` tant que LLVM/`clang` et les headers C de développement FFmpeg (`ffmpeg-next`) ne sont pas installés sur la machine.

## Ce que fait MDE

```text
Ton idée ──► ton IA écrit film.mdsl ──► MDE le contrôle et lui en montre des images ──► l'IA corrige ──► MP4
```

- **Un vrai studio, pas un modèle à remplir.** Typographie, dessin, scènes 3D avec matières et lumières, vraies vidéos, musique, voix et sous-titres, dans un seul film.
- **Ton IA, ton choix.** Claude Code, Cursor, un modèle sur ton PC avec Ollama ou LM Studio, une clé ou un compte que tu as déjà.
- **L'IA voit son travail.** Après chaque changement, MDE contrôle le film et en envoie des images à l'IA. Elle corrige ce qui ne va pas avant que tu le voies.
- **Sa propre fenêtre.** Écrite en Rust et dessinée par ta carte graphique, elle montre tes films, les lit, les monte et parle avec ton IA. Aucun navigateur n'est nécessaire.
- **Fait pour les petits PC.** Un rendu à la fois, et une liste d'outils courte pour l'IA : de 51 747 à 18 665 signes (mesuré).

**« Caret »**, la vidéo ci-dessus, a été faite par une IA avec MDE, en anglais, avec le langage `film.mdsl`. Un même curseur de texte la traverse, et chaque phrase montre une chose que MDE sait faire :

| Phrase de la vidéo | Ce que tu vois |
| --- | --- |
| Write one line. It becomes a thing. (Écris une ligne, elle devient une chose) | Une ligne de texte, puis l'objet 3D qu'elle décrit |
| Say it once. Get eighty. (Dis-le une fois, il y en a quatre-vingts) | Une boucle du langage : quatre-vingts dominos à partir d'un seul |
| Or two hundred thousand. (Ou deux cent mille) | Des points de lumière, déplacés par quelques lignes de code |
| Wake a still picture. (Réveille une image fixe) | Un tableau découpé par `study_picture`, puis mis en mouvement |
| Miss a letter? It says where. (Une lettre oubliée ? Il dit où) | L'erreur, sa ligne et sa correction |
| 85% less to write. (85 % de moins à écrire) | Le même film : 7 137 caractères au lieu de 46 174 (mesuré) |
| Take it anywhere. (Emmène-le partout) | Le même objet dans huit lieux en 3D |

Une autre, en français : [Le point sur les i](https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/le-point-sur-les-i.mp4) (1 minute).

<p align="center"><img src="docs/guide-visuel/lieux-3d.webp" width="100%" alt="Dix lieux dessinés par le moteur 3D de MDE : désert, temple, pyramides, statue, ville, montagnes, mer, studio, village et forêt"></p>

## Démarrer en quatre étapes

| Étape | Ce que tu fais |
| --- | --- |
| **1. Télécharger** | Le zip de ton système dans la [dernière version](https://github.com/inovachrist-eng/motion-design-everything/releases/latest) : environ 170 Mo pour Windows, 210 Mo pour Linux |
| **2. Installer** | Windows : lance `MotionStudio-Installer.exe`. Linux : `./MotionStudio`. La fenêtre s'ouvre. Ensuite, elle propose seule les nouvelles versions et ne télécharge que les fichiers changés |
| **3. Brancher ton IA** | Page **Modèles** : un compte, une clé ou un modèle de ton PC. Pour Claude Code, Cursor, Gemini ou Windsurf : **Réglages**, « Copier pour Claude Code » ou « Copier pour une autre IA » |
| **4. Demander** | Écris ton idée dans la barre du bas, avec le sujet, la durée et les faits. Ou appuie sur **Monter une vidéo de moi** |

> [!NOTE]
> Windows peut afficher « Windows a protégé votre ordinateur » : le programme n'est pas encore signé. Au premier lancement, MDE télécharge le navigateur qui dessine les films (130 Mo, une seule fois).

Toute la visite, en images et sans code : [Comment ça marche](docs/COMMENT_CA_MARCHE.md).

## Le langage MDE : `film.mdsl`

Un film est un texte court, `film.mdsl`, et rien d'autre : le JSON n'est plus accepté. MDE le compile pour ses moteurs. Celui-ci fait tomber trois boules orange l'une après l'autre, sous un titre :

```mdsl
mde 5
title "Ma première vidéo"
direction { format 16:9, theme dark-luxe, fps 30, syncMode fixed, voiceSource silent, captions false, sfx false }

let orange = #ff4d12

scene boules "Trois boules tombent" 4s {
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
  layer ./titre.tsx { from 0.8s, texte Bonjour }
}
```

Ces 23 lignes remplacent 92 lignes de JSON. Sur un film entier, l'écart se creuse : « Caret », une minute, tient en 161 lignes au lieu de 2 989. [Le même film écrit des deux façons, et pourquoi on a changé](examples/caret/README.fr.md).

Ce que le langage apporte :

| | |
| --- | --- |
| **Court à écrire** | Pas de guillemets autour des mots, pas de virgules entre les lignes. Les mots du langage sont en anglais (`scene`, `layer`, `object`, `for`) ; les réglages gardent leur nom |
| **Le dire une fois** | `let`, `template` et `include`, les boucles `for`, `if`, `default scene`, `import ./commun.mdsl` |
| **Unités et calculs** | `600ms`, `2min`, `20cm`, `90deg`, et `($i * 0.5s)` calculé avant le rendu. Une unité qui ne va pas avec le réglage est signalée |
| **Des erreurs claires** | La ligne, la colonne, ce qui ne va pas et comment le corriger, en français ou en anglais (`--lang en`). Une clé écrite deux fois est une erreur |
| **Du code dedans** | Composants (`./titre.tsx`), HTML, CSS et shaders WGSL, par leur chemin ou entre accents graves, gardés à l'identique |
| **Sûr pour les IA** | Paramètres typés (`size: number 40..200`), composants décrits avec `extern`, un avertissement pour chaque nom jamais lu, `match`, `..$base`, et `mde-lang explain` pour chaque erreur |
| **Tes promesses** | `film.promises.mdsl` garde ce que tu as demandé (`max-duration 60s`, `format 9:16`). Chaque film est vérifié dessus, et l'IA ne peut pas le changer |
| **Une seule source** | `film.mdsl` est ce que toi, l'IA et la fenêtre écrivez. `film.json` est un fichier interne que le programme en fabrique : personne ne l'écrit, et un film resté en JSON est refusé avec un message clair |

```powershell
cargo run -p ms-mde-lang --bin mde-lang -- check film.mdsl
cargo run -p ms-mde-lang --bin mde-lang -- explain prop-inconnue
```

Tu les lances rarement toi-même : quand un projet a un `film.mdsl`, l'IA écrit ce fichier, et MDE le compile à chaque fois que le film est enregistré ou prévisualisé. Pour aller plus loin : [le langage, tel que l'IA l'apprend](.agents/skills/mde/references/film-mdsl.md) (en anglais), et [pourquoi et comment il a été fait](docs/architecture/mde-dsl.md). Pour l'écrire à la main, [l'extension VS Code](editors/vscode-mdsl) le colore et le complète.

## Un atelier pour l'IA de ton choix

MDE travaille pour la vidéo comme un agent travaille pour le code : l'IA lit ton film, le change, le contrôle et te montre chaque étape.

| Tu choisis | Ce que ça fait |
| --- | --- |
| **L'IA, et son modèle précis** | Sur ton PC avec Ollama ou LM Studio, avec une clé, ou avec un compte que tu as déjà, comme Antigravity. Le modèle choisi est celui qui répond |
| **Les skills** | Des méthodes, dans un dossier avec un `SKILL.md`. L'IA en lit une seulement quand ta demande en a besoin. Celle des films est [`mde`](.agents/skills/mde/SKILL.md) |
| **Les serveurs MCP** | Des programmes qui lui donnent d'autres outils. Colle leur texte `mcp.json` ou leur commande |
| **Les plugins** | Un dossier qui apporte ensemble des skills et des serveurs. Ses serveurs restent éteints jusqu'à ce que tu les allumes |
| **Les automatismes** | Le moteur contrôle le film après chaque changement, et l'IA corrige ce qu'il refuse. Si tu le veux, elle répare aussi une vidéo ratée et relit son travail |

L'**atelier** relie tous les films : composants, sons, styles et leçons y sont rangés dans `Documents/Motion Studio/Atelier`, en fichiers simples et reliés comme des notes. Ton IA y cherche avant de créer et y garde ce qui a marché. Une fiche n'est dite validée que si quelque chose le prouve. Le rangement du savoir : [skills.md](docs/architecture/skills.md).

## MDE est aussi un serveur MCP

Claude Code, Cursor et d'autres IA peuvent piloter MDE de l'extérieur, avec le serveur MCP de [`apps/mcp-server`](apps/mcp-server). Il parle avec le programme sur `127.0.0.1:4789` : ce que fait l'IA se voit dans la fenêtre au même moment.

Le programme écrit le branchement pour toi, dans les **Réglages** : « Copier pour Claude Code » donne une commande à coller dans un terminal, et « Copier pour une autre IA » le texte de son fichier `mcp.json`.

| L'IA peut | Avec les outils |
| --- | --- |
| Créer un projet et écrire le film | `project_create`, `project_write` (un `film.mdsl` est compilé, ses erreurs données avec leur ligne) |
| Voir le film avant le rendu | `project_preview` : une image avec les moments demandés, ou douze images à la suite |
| Lancer et suivre le rendu | `project_render`, `project_render_status` |
| Réutiliser ce qui a marché | `atelier_search`, `atelier_use`, `atelier_save` |
| Travailler le son et les vraies vidéos | `check_sound`, `analyze_rhythm`, `project_prepare_video`, `study_video` |

La liste complète : [les outils MCP](docs/MCP_SPECIFICATION.md).

## Comment les morceaux se parlent

```text
Toi ──► fenêtre (Rust) ───┐
                          ├──► programme Rust, 127.0.0.1:4789 ──► file des rendus ──► moteurs ──► MP4
Ton IA ──► outils MCP ────┘         (API et direct)
              │
              └── film.mdsl ──► ms-mde-lang ──► moteurs
```

L'**atelier** relie tous les films : composants, sons, styles et leçons y sont rangés dans `Documents/Motion Studio/Atelier`, en fichiers simples et reliés comme des notes. Ton IA y cherche avant de créer et y garde ce qui a marché ; la page Atelier montre chaque chose pour ce qu'elle est : une image, un son à écouter, des couleurs, du code. Une fiche n'est dite validée que si quelque chose le prouve. Le rangement du savoir est décrit dans [skills.md](docs/architecture/skills.md).

La fenêtre appelle le programme directement, sans passer par le réseau. Ce qu'une IA fait de l'extérieur s'y voit au même moment.

## Où est quoi

| Dossier | Ce qu'on y trouve | Langage |
| --- | --- | --- |
| [`crates/ms-app`](crates/ms-app) | **La fenêtre** : films, montage, discussion avec l'IA, ses outils et ses modèles, atelier, réglages | Rust (egui) |
| [`crates/`](crates) | **Le programme** : ouvre la fenêtre, sert l'API et l'icône, garde la file des rendus. **Le moteur 3D** ([`ms-scene`](crates/ms-scene)) dessine les scènes en volume | Rust |
| [`crates/ms-mde-lang`](crates/ms-mde-lang) | **Le langage MDE** : `film.mdsl`, le seul format d'un film, compilé pour les moteurs, et la commande `mde-lang` | Rust, sans dépendance |
| [`editors/vscode-mdsl`](editors/vscode-mdsl) | **Couleurs et extraits** pour `film.mdsl` dans VS Code, Cursor ou Windsurf | JSON |
| [`packages/`](packages) | **Les moteurs vidéo** : dessin, animation, contrôle, son | TypeScript |
| [`apps/mcp-server/`](apps/mcp-server) | **La prise pour les IA** : les outils que Claude Code utilise | TypeScript |
| [`.agents/skills/`](.agents/skills) | **Le savoir-faire** : comment faire un bon film. Le principal est [`mde`](.agents/skills/mde/SKILL.md) | Texte |
| [`scripts/`](scripts) | **Les commandes** : rendre, contrôler, parler, fabriquer le zip | JavaScript |
| [`docs/`](docs) | Les explications. Les anciens plans sont dans [`docs/archives/`](docs/archives) | Texte |
| [`benchmarks/`](benchmarks) | Les épreuves qui mesurent la qualité du travail d'une IA | JSON |
| [`schemas/`](schemas), [`examples/`](examples) | Le format interne des moteurs, et des films d'exemple | JSON, MDE |

Tes projets et tes films d'essai (`films/`, `entrainement/`) restent sur ton ordinateur et ne vont jamais sur GitHub. La base et les fichiers temporaires vont dans le dossier de données du système (`%LOCALAPPDATA%\MotionStudio` ou `~/.local/share/MotionStudio`).

## Travailler sur MDE

Il faut Rust, Node 24, FFmpeg et Chrome.

```powershell
npm ci
cargo run -p ms-app --example ouvre -- --donnees tmp/essai
```

La fenêtre s'ouvre avec ses données à part. Les règles et les contrôles sont dans [CONTRIBUTING.md](CONTRIBUTING.md).

Avant une pull request, les mêmes contrôles que le pipeline :

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run docs:check
```

Les règles sont dans [CONTRIBUTING.md](CONTRIBUTING.md). Quand une API, un outil MCP ou une skill change, [`docs/doc-map.json`](docs/doc-map.json) dit quelle page doit suivre.

### Fabriquer le programme à télécharger

```powershell
cargo build --release -p ms-runtime -p ms-scene -p ms-mde-lang -p ms-colis
node scripts/make-package.mjs --program target/release/MotionStudio.exe --out paquet/MotionStudio
node scripts/check-package.mjs paquet/MotionStudio
```

`make-package` pose à côté `paquet/MotionStudio-Installer.exe`, le seul fichier que la personne lance sous Windows : il installe, met à jour et désinstalle. La dernière commande se sert du paquet comme une personne neuve : lancer, créer un projet, le rendre avec une voix, contrôler la vidéo.

### Du code au téléchargement

```mermaid
flowchart LR
  D[Départ] --> R[Programme Rust] & M[Outils de l'IA] & V[Moteurs vidéo] & D3[Moteur 3D] & T[Documentation]
  R & M & V & D3 & T --> F[Fabriquer<br/>Windows, Linux] --> E[Essayer<br/>Windows, Linux] --> A[Répéter la release] --> B[Bilan]
  B -. sur main .-> L[Release]
```

- **Rapide** (`.github/workflows/rapide.yml`) tourne à chaque envoi d'une branche de travail : seulement les contrôles, côte à côte.
- **Pipeline** (`.github/workflows/pipeline.yml`) tourne sur `main`, sur une demande de fusion, ou à la main. Les zips essayés restent 30 jours en bas de la page de l'exécution.
- **Release** (`.github/workflows/release.yml`) publie, sans les refabriquer, les zips du dernier pipeline réussi sur `main`. Elle part toute seule, ou à la main : Actions, Release, « Run workflow ».
- **La version** vient des messages de commit : `fix:` donne 0.1.1, `feat:` donne 0.2.0. `docs:`, `ci:` ou `refactor:` seuls ne publient rien. À la main, on peut choisir le niveau.

## Documentation

| Pour | Lis |
| --- | --- |
| Se servir de MDE, sans code | [Comment ça marche, en images](docs/COMMENT_CA_MARCHE.md) |
| Écrire un film | [Le langage `film.mdsl`](.agents/skills/mde/references/film-mdsl.md), [la skill `mde`](.agents/skills/mde/SKILL.md) |
| Comprendre le programme | [L'architecture](docs/ARCHITECTURE.md), [le moteur 3D](docs/architecture/moteur-3d.md), [les données](docs/DATA_MODEL.md) |
| Brancher une IA | [Les outils MCP](docs/MCP_SPECIFICATION.md), [les skills](docs/SKILLS_SPECIFICATION.md) |
| Suivre le projet | [Le plan du logiciel](docs/PLAN_LOGICIEL.md), [l'historique](CHANGELOG.md), [la synthèse des critiques et de l'audit](docs/architecture/synthese-comportements.md) |
| Les films longs | [Le moteur des films longs](docs/architecture-v8/ARCHITECTURE_V8.md) et [sa mise en scène](docs/architecture-v8/V9_STAGING.md) |

## Licence

[Apache 2.0](LICENSE). Les outils tiers gardent la leur.

## Crédits

MDE a été construit avec l'aide de Claude, ChatGPT, DeepSeek et Antigravity, et grâce à de nombreux projets libres : voir [CREDITS.md](CREDITS.md).
