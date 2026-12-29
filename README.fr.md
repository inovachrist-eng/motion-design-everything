**Français** · [English](README.md)

# Motion Design Everything (MDE)

<p align="center"><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/le-point-sur-les-i.mp4"><img src="docs/guide-visuel/le-point-sur-les-i.webp" width="100%" alt="Le point sur les i : une boule orange sert de point au i de chaque mot et traverse des lettres en 3D, dix lieux, de vraies vidéos et un zoom sans fin"></a></p>

<p align="center"><b><a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/guide-visuel/le-point-sur-les-i.mp4">▶ Voir la vidéo entière, avec le son</a></b> (1 minute)</p>

**« Le point sur les i »** a été faite par une IA avec MDE. Une boule orange est le point du i de chaque mot, et chaque mot montre une chose que MDE sait faire :

| Mot | Ce qu'on y voit |
| --- | --- |
| point, vite | Dessin et typographie animés, calés sur la musique |
| ligne, matière | Le moteur 3D : métal, marbre, bois, reflets, ombres |
| brille | Un mot plat qui devient un volume, brille et se déforme (WebGL) |
| ici | Le même mot dans dix lieux en 3D |
| vie | De vraies vidéos, puis une méduse en 150 000 points de lumière |
| infini, imagine | Un zoom sans fin, et le flou de mouvement |

MDE fabrique des vidéos de motion design. Tu décris ta vidéo à une IA comme Claude Code, elle écrit le film, et MDE le dessine, l'anime et en fait un MP4. Sa propre fenêtre, écrite en Rust et dessinée par ta carte graphique, montre tes films, les lit, les monte et parle avec ton IA. Aucun navigateur n'est nécessaire pour s'en servir.

Tout tourne sur ton ordinateur, sur `127.0.0.1`.

<p align="center"><img src="docs/guide-visuel/lieux-3d.webp" width="100%" alt="Dix lieux dessinés par le moteur 3D de MDE : désert, temple, pyramides, statue, ville, montagnes, mer, studio, village et forêt"></p>

**Tu découvres MDE ?** Lis [Comment ça marche, en images](docs/COMMENT_CA_MARCHE.md), sans code. **Tu veux l'essayer ?** Prends le zip dans la [dernière version](https://github.com/inovachrist-eng/motion-design-everything/releases/latest).

## Un atelier pour l'IA de ton choix

MDE travaille pour la vidéo comme un agent travaille pour le code : l'IA lit ton film, le change, le contrôle et te montre chaque étape.

| Tu choisis | Ce que ça fait |
| --- | --- |
| **L'IA, et son modèle précis** | Sur ton PC avec Ollama ou LM Studio, avec une clé, ou avec un compte que tu as déjà, comme Antigravity. Le modèle choisi est celui qui répond |
| **Les skills** | Des méthodes, dans un dossier avec un `SKILL.md`. L'IA en lit une seulement quand ta demande en a besoin |
| **Les serveurs MCP** | Des programmes qui lui donnent d'autres outils. Colle leur texte `mcp.json` ou leur commande |
| **Les plugins** | Un dossier qui apporte ensemble des skills et des serveurs. Ses serveurs restent éteints jusqu'à ce que tu les allumes |
| **Les automatismes** | Le moteur contrôle le film après chaque changement, et l'IA corrige ce qu'il refuse. Si tu le veux, elle répare aussi une vidéo ratée et relit son travail |

Il est fait pour les petits PC et les petits budgets. Ce que l'atelier contient déjà est proposé avant d'écrire du neuf, un outil n'est décrit que quand il sert, et ce qui a été lu il y a longtemps quitte la discussion. La liste des outils envoyée à l'IA est passée de 51 747 à 18 665 signes (mesuré).

MDE est aussi lui-même un serveur MCP : Claude Code et d'autres peuvent le piloter de l'extérieur.

## Où est quoi

| Dossier | Ce qu'on y trouve | Langage |
| --- | --- | --- |
| [`crates/ms-app`](crates/ms-app) | **La fenêtre** : films, montage, discussion avec l'IA, ses outils et ses modèles, atelier, réglages | Rust (egui) |
| [`crates/`](crates) | **Le programme** : ouvre la fenêtre, sert l'API et l'icône, garde la file des rendus. **Le moteur 3D** ([`ms-scene`](crates/ms-scene)) dessine les scènes en volume | Rust |
| [`crates/ms-mde-lang`](crates/ms-mde-lang) | **Le langage MDE** : `film.mdsl`, un texte court compilé en `film.json`. [Pourquoi et comment](docs/architecture/mde-dsl.md) | Rust |
| [`portail/`](portail) | **L'ancien portail**, dans le navigateur : les voix et les mises en page y sont encore | React |
| [`packages/`](packages) | **Les moteurs vidéo** : dessin, animation, contrôle, son | TypeScript |
| [`apps/mcp-server/`](apps/mcp-server) | **La prise pour les IA** : les outils que Claude Code utilise | TypeScript |
| [`.agents/skills/`](.agents/skills) | **Le savoir-faire** : comment faire un bon film. Le principal est [`mde`](.agents/skills/mde/SKILL.md) | Texte |
| [`scripts/`](scripts) | **Les commandes** : rendre, contrôler, parler, fabriquer le zip | JavaScript |
| [`docs/`](docs) | Les explications. Les anciens plans sont dans [`docs/archives/`](docs/archives) | Texte |
| [`benchmarks/`](benchmarks) | Les épreuves qui mesurent la qualité du travail d'une IA | JSON |
| [`schemas/`](schemas), [`examples/`](examples) | Le format des films, et des exemples | JSON |

Tes projets et tes films d'essai (`films/`, `entrainement/`) restent sur ton ordinateur et ne vont jamais sur GitHub. La base et les fichiers temporaires vont dans le dossier de données du système (`%LOCALAPPDATA%\MotionStudio` ou `~/.local/share/MotionStudio`).

## Comment les morceaux se parlent

```text
Toi ──► fenêtre (Rust) ───┐
                          ├──► programme Rust, 127.0.0.1:4789 ──► file des rendus ──► moteurs ──► MP4
Claude Code ──► outils ───┘         (API et direct)
```

L'**atelier** relie tous les films : composants, sons, styles et leçons y sont rangés dans `Documents/Motion Studio/Atelier`, en fichiers simples et reliés comme des notes. Ton IA y cherche avant de créer et y garde ce qui a marché ; la page Atelier montre chaque chose pour ce qu'elle est : une image, un son à écouter, des couleurs, du code. Une fiche n'est dite validée que si quelque chose le prouve. Le rangement du savoir est décrit dans [skills.md](docs/architecture/skills.md).

La fenêtre appelle le programme directement, sans passer par le réseau. Ce qu'une IA fait de l'extérieur s'y voit au même moment. L'ancien portail passe par l'API : ses types sont générés depuis Rust (`portail/src/services/api/types/`), donc les deux ne peuvent pas se contredire.

## Travailler sur MDE

Il faut Rust, Node 24, FFmpeg et Chrome.

```powershell
npm ci
.\scripts\start-dev.ps1
```

L'ancien portail s'ouvre sur `http://127.0.0.1:4790`, avec rechargement immédiat. Pour essayer la fenêtre avec ses données à part : `cargo run -p ms-app --example ouvre -- --donnees tmp/essai`. Les règles et les contrôles sont dans [CONTRIBUTING.md](CONTRIBUTING.md).

## Fabriquer le programme à télécharger

```powershell
npm run build:portail
cargo build --release -p ms-runtime -p ms-scene -p ms-colis
node scripts/make-package.mjs --program target/release/MotionStudio.exe --out paquet/MotionStudio
node scripts/check-package.mjs paquet/MotionStudio
```

`make-package` pose à côté `paquet/MotionStudio-Installer.exe`, le seul fichier que la personne lance sous Windows : il installe, met à jour et désinstalle.

La dernière commande se sert du paquet comme une personne neuve : lancer, créer un projet, le rendre avec une voix, contrôler la vidéo.

## Du code au téléchargement

```mermaid
flowchart LR
  D[Départ] --> R[Programme Rust] & P[Portail] & M[Outils de l'IA] & V[Moteurs vidéo] & D3[Moteur 3D] & T[Documentation]
  R & P & M & V & D3 & T --> F[Fabriquer<br/>Windows, Linux] --> E[Essayer<br/>Windows, Linux] --> A[Répéter la release] --> B[Bilan]
  B -. sur main .-> L[Release]
```

- **Pipeline** (`.github/workflows/pipeline.yml`) tourne à chaque envoi. Les zips essayés restent 30 jours en bas de la page de l'exécution.
- **Release** (`.github/workflows/release.yml`) publie, sans les refabriquer, les zips du dernier pipeline réussi sur `main`. Elle part toute seule, ou à la main : Actions, Release, « Run workflow ».
- **La version** vient des messages de commit : `fix:` donne 0.1.1, `feat:` donne 0.2.0. `docs:`, `ci:` ou `refactor:` seuls ne publient rien. À la main, on peut choisir le niveau.

## Pour aller plus loin

- [Le plan du logiciel](docs/PLAN_LOGICIEL.md) : ce qui est fait, ce qui vient
- [L'architecture](docs/ARCHITECTURE.md), [le moteur 3D](docs/architecture/moteur-3d.md), [les données](docs/DATA_MODEL.md), [les outils MCP](docs/MCP_SPECIFICATION.md), [la synthèse des critiques et de l'audit](docs/architecture/synthese-comportements.md)
- [Le moteur des films longs](docs/architecture-v8/ARCHITECTURE_V8.md) et [sa mise en scène](docs/architecture-v8/V9_STAGING.md)
- [L'historique](CHANGELOG.md)

## Licence

[Apache 2.0](LICENSE). Les outils tiers gardent la leur.

## Crédits

MDE a été construit avec l'aide de Claude, ChatGPT, DeepSeek et Antigravity, et grâce à de nombreux projets libres : voir [CREDITS.md](CREDITS.md).
