<p align="center">
  <a href="README.md">English</a> · <strong>Français</strong> · <a href="docs/README.md">📚 Accueil Docs</a>
</p>

<h1 align="center">🎬 Motion Design Everything (MDE)</h1>

<p align="center">
  <strong>Tu décris une vidéo. Ton IA l'écrit. MDE la dessine, l'anime et te donne le MP4.</strong><br>
  Libre et open source pour Windows &amp; Linux — tourne en local sur <code>127.0.0.1</code>.
</p>

<p align="center">
  <a href="https://github.com/inovachrist-eng/motion-design-everything/actions/workflows/pipeline.yml"><img src="https://github.com/inovachrist-eng/motion-design-everything/actions/workflows/pipeline.yml/badge.svg" alt="CI Pipeline"></a>
  <a href="https://github.com/inovachrist-eng/motion-design-everything/releases/latest"><img src="https://img.shields.io/badge/version-v0.7.7-blue" alt="Version"></a>
  <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Node.js-24-339933?logo=node.js&logoColor=white" alt="Node.js">
  <img src="https://img.shields.io/badge/plateforme-Windows%20%7C%20Linux-lightgrey" alt="Plateformes">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-Apache--2.0-green" alt="Licence"></a>
</p>

<p align="center">
  <a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/assets/visual-guide/previous-vs-current.mp4">
    <img src="docs/assets/visual-guide/previous-vs-current.webp" width="100%" alt="Previous Version vs Current Version : MDE v0.7.5 vs moteur Rust v0.7.6">
  </a>
</p>
<p align="center"><b><a href="docs/assets/visual-guide/previous-vs-current.mp4">▶ Voir Previous Version vs Current Version, avec le son</a></b> (1 min, en anglais)</p>

<p align="center">
  <a href="https://cdn.jsdelivr.net/gh/inovachrist-eng/motion-design-everything@main/docs/assets/visual-guide/caret.mp4">
    <img src="docs/assets/visual-guide/caret.webp" width="100%" alt="Caret : un curseur de texte bleu devient objet 3D, dominos et 200 000 points de lumière">
  </a>
</p>
<p align="center"><b><a href="docs/assets/visual-guide/caret.mp4">▶ Voir « Caret », avec le son</a></b> (1 min, en anglais)</p>

<p align="center">
  <a href="#-démarrage-rapide">Démarrage</a> ·
  <a href="#-architecture--benchmarks-mesurés">Architecture</a> ·
  <a href="#-le-langage-mde-filmmdsl">MDSL</a> ·
  <a href="#-atelier-ia--serveur-mcp">MCP</a> ·
  <a href="#-structure-du-dépôt">Structure</a> ·
  <a href="#-documentation-en--fr">Docs</a> ·
  <a href="#-cicd--performance-build">CI/CD</a> ·
  <a href="#-contribution">Contribuer</a>
</p>

---

## 🚀 Démarrage rapide

| Étape | Action |
| --- | --- |
| **1. Télécharger** | L'archive pour ton OS depuis la [dernière release](https://github.com/inovachrist-eng/motion-design-everything/releases/latest) (`MotionStudio-windows-x64.zip` ou `MotionStudio-linux-x64.zip`). |
| **2. Installer** | **Windows :** lance `MotionStudio-Installer.exe`. **Linux :** lance `./MotionStudio`. Mises à jour signées Ed25519 (seuls les fichiers modifiés sont téléchargés). |
| **3. Connecter l'IA** | Dans **Modèles**, choisis Ollama / LM Studio, une clé API ou un compte connecté. Pour Claude Code, Cursor, Gemini ou Windsurf : **Réglages**. |
| **4. Créer** | Décris ta vidéo (sujet, durée, faits). L'IA écrit `film.mdsl`, regarde l'aperçu, corrige, puis exporte le MP4. |

Pour contribuer depuis les sources (Rust, Node.js 24, FFmpeg) :

```powershell
npm ci
cargo run -p ms-app --example ouvre -- --donnees tmp/essai
```

---

## 🏗️ Architecture & benchmarks mesurés

MDE déporte les chemins critiques 2D/audio/3D dans des crates pur Rust (`ms-2d`, `ms-audio`, `ms-scene`, `ms-mde-lang`) tout en restant 100 % local sur `127.0.0.1:4789`.

```text
Toi ──► Fenêtre Rust (ms-app, egui/wgpu) ──┐
                                            ├──► Runtime local (127.0.0.1:4789) ──► File de rendu ──► MP4
IA  ──► Serveur MCP (apps/mcp-server, TS) ─┘
                 │
                 └── film.mdsl ──► ms-mde-lang ──► ms-2d / ms-scene / ms-audio
```

| Brique | Ancien moteur (`v0.7.5`) | Implémentation Rust (`v0.7.6+`) |
| --- | --- | --- |
| **2D & typographie** | Chromium headless + Playwright + Canvas2D | **`ms-2d`** : `vello_cpu 0.4` + `harfrust 0.15` (**0 Chromium** sur calques natifs) |
| **Audio & FFT** | FFmpeg CLI multi-passes | **`ms-audio`** : `symphonia 0.5` + `realfft 3.5` + `ebur128 0.1` (**0 dépendance C**, vraie FFT 64 bandes) |
| **Mastering audio** | `loudnorm` 1 passe | **`ms-audio` + `rubato 0.16`** : limiteur brickwall true-peak **oversamplé 4×** |
| **Moteur 3D (`wgpu`)** | Pivots figés, verre non trié | **`ms-scene`** : biseaux, trous, tri du verre, ACES Filmic, métriques `P50/P95/P99` |
| **Langage de film** | JSON verbeux | **`ms-mde-lang`** : `film.mdsl`, zéro dépendance externe, diagnostics bilingues |
| **IDE bureau** | Tiroir fixe | **`ms-app` (`egui`/`wgpu`)** : barre IA redimensionnable, aperçu adaptatif `Proxy/HD`, plugins Ed25519 |

### Benchmarks mesurés (`Windows 11 · Intel i5-7300U 2c/4t · 8 Go RAM · --release`)

| Benchmark | Avant (`v0.7.5`) | Actuel Rust (`v0.7.6`) | Gain mesuré |
| --- | ---: | ---: | --- |
| **600f `1920×1080 @ 60 fps` 2D MP4** | `134,0 s` (`224 ms/f`, Chromium) | **`11,95 s`** (`15,37 ms/f` moy) | **`11,2×` plus rapide** (`-91,1 %`) |
| **Rendu pur 2D (`--out rien`, 1080p)** | N/D | **`9,19 ms/f` moy** (`7,77 ms` P50) | **`108+ FPS`** CPU Rust |
| **Analyse audio 60 s WAV** | `669–1 170 ms` (FFmpeg CLI) | **`162,9 ms` interne** (`220 ms` wall) | **`3,0×–5,3×` plus rapide** |
| **Concat 4×2s 720p30 (tous `cut`)** | `4 453 ms` | **`512 ms`** (`-c copy`) | **`8,7×` plus rapide** |
| **Taille du film (`Caret`, 1 min)** | `46 174` signes (JSON) | **`7 137` signes** (`film.mdsl`) | **`-85 %`** de caractères |
| **4 outils MCP optimisés** | `40 126 B` | **`7 773 B`** | **`-80,6 %`** de payload |

<p align="center"><img src="docs/assets/visual-guide/lieux-3d.webp" width="100%" alt="Dix lieux 3D rendus par ms-scene"></p>

---

## 🎬 Le langage MDE (`film.mdsl`)

```mdsl
mde 5
title "Ma première vidéo"
direction { format 16:9, theme dark-luxe, fps 30, syncMode fixed, voiceSource silent, captions false, sfx false }

let orange = #ff4d12

scene balls "Trois balles tombent" 4s {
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
}
```

Voir les [exemples de films](examples/), le [comparatif Caret JSON vs MDSL](examples/caret/README.md) et l'[extension VS Code](editors/vscode-mdsl/).

## 🤖 Atelier IA & serveur MCP

MDE expose un serveur MCP local ([`apps/mcp-server`](apps/mcp-server/)) sur `127.0.0.1:4789`. La source de vérité unique des skills, règles, agents et hooks est [`.agents/`](.agents/) (pointée par [`CLAUDE.md`](CLAUDE.md)).

- Spécification MCP : [`docs/en/MCP_SPECIFICATION.md`](docs/en/MCP_SPECIFICATION.md)

---

## 📁 Structure du dépôt

```text
motion-design-everything/
├── .agents/              # Source de vérité unique : skills, règles, agents et hooks IA
├── .github/              # Pipeline CI unifié, Release, Benchmark et PR Title
├── apps/
│   └── mcp-server/       # Serveur MCP TypeScript (pont 127.0.0.1:4789)
├── benchmarks/           # Suites unifiées, métriques, JSON vs MDSL et rapports Carre
├── crates/               # Workspace Rust (18 crates : ms-app, ms-2d, ms-audio, ms-scene, ms-mde-lang…)
├── docs/
│   ├── en/               # Documentation anglaise (+ BUILD_CI_AUDIT.md)
│   ├── fr/               # Documentation française (+ AUDIT_BUILD_CI.md)
│   ├── assets/           # Diagrammes, aperçus WebP et vidéos partagés
│   ├── doc-map.json      # Correspondance code → documentation (contrôle de dérive)
│   └── README.md         # Accueil bilingue
├── editors/
│   └── vscode-mdsl/      # Extension VS Code pour .mdsl
├── entrainement/         # Journal d'entraînement (HISTORIQUE.md suivi ; médias gitignorés)
├── examples/             # Films d'exemple
├── licenses/             # Licences tierces
├── packages/             # 9 paquets TypeScript (moteurs, schémas, Atelier)
├── schemas/              # Contrats actifs (mcp-tools.txt, mdsl-words.txt, mde-v6.schema.json)
└── scripts/              # Scripts de rendu, packaging, versioning et vérification
```

---

## 📚 Documentation (EN / FR)

- **Français (`docs/fr/`)** : [Index](docs/fr/README.md) · [Guide utilisateur](docs/fr/GUIDE_UTILISATEUR.md) · [Architecture](docs/fr/ARCHITECTURE.md) · [Langage MDSL](docs/fr/architecture/mde-dsl.md) · [Artistique en Rust](docs/fr/architecture/artistique-rust.md) · **[Audit Build & CI/CD](docs/fr/AUDIT_BUILD_CI.md)**
- **English (`docs/en/`)** : [Index](docs/en/README.md) · [How It Works](docs/en/HOW_IT_WORKS.md) · [Architecture](docs/en/ARCHITECTURE.md) · [MCP Spec](docs/en/MCP_SPECIFICATION.md) · [Engine 3D](docs/en/architecture/engine-3d.md) · [Updates](docs/en/architecture/updates.md) · **[Build & CI Audit](docs/en/BUILD_CI_AUDIT.md)**

---

## ⚙️ CI/CD & performance Build

Le workflow unifié [`.github/workflows/pipeline.yml`](.github/workflows/pipeline.yml) (`Pipeline`) regroupe les contrôles rapides sur toutes les branches et le packaging/E2E complet sur `main`, PR et lancements manuels. [`.github/workflows/release.yml`](.github/workflows/release.yml) publie les archives déjà testées sur `main`.

- **Objectifs de conception Vague B *(non encore mesurés)* :** feedback local ciblé `5–15 s` · validation d'un module `30–90 s` · CI complète cache chaud `2–5 min`. Détails et mesures réelles : [`docs/fr/AUDIT_BUILD_CI.md`](docs/fr/AUDIT_BUILD_CI.md).

---

## 🤝 Contribution

Consulte [`CONTRIBUTING.md`](CONTRIBUTING.md). Vérifications locales avant PR :

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run docs:check
node scripts/check-docs-drift.mjs --self-test
```

## 📄 Licence & crédits

Licence [Apache 2.0](LICENSE). Voir [CREDITS.md](CREDITS.md) et [`licenses/`](licenses/).
