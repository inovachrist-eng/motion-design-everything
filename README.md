# Motion Studio

Environnement local de production de motion design piloté par plusieurs agents IA, combinant la **légèreté et la sûreté de Rust** (`MotionStudio.exe`) avec la **polyvalence créative de Node.js / React** (Remotion, GSAP, Motion, Three.js, Lottie, Lucide, Tailwind CSS v4).

## Architecture retenue (Option A)

- **Runtime Windows (`MotionStudio.exe`, Rust)** : daemon léger en arrière-plan (sans console en production), icône dans la zone de notification Windows, API HTTP + WebSocket/SSE sur `127.0.0.1:PORT`, base SQLite (SQLx), monitoring système Windows, gestionnaire de jobs et supervision des processus via Windows Job Objects.
- **Portail Web (`portail/`)** : React 19 + React Router DOM + Three.js + GSAP + Motion + Lottie + Lucide + Tailwind CSS v4, servi localement par `MotionStudio.exe` sur `http://127.0.0.1:4789/`.
- **Synthèse Vocale Multilingue (TTS)** : 3 niveaux au choix — **Edge Neural (Gratuit, 40+ langues, voix humaines `msedge-tts`)**, **Mode Local Offline** (fallback Windows SAPI, zéro clé API) ou **API Externe** (OpenAI `gpt-4o-mini-tts` / ElevenLabs Multilingue v2), exposé dans l'API Rust (`/api/tts/*`), le MCP (`list_voices`, `generate_voiceover`) et le Portail (`/voice`).
- **SDK `@motion-studio/artistique` V4 (`.mde.json`, `packages/artistique/`)** : format déclaratif avec **Injection de Dépendances (DI) sécurisée** (`imports.web`, `imports.assets`, `imports.data`, `imports.audio`), **Tailwind CSS v4** offline avec **3D transforms natifs**, icônes **Lucide SVG**, 8+ layouts documentaires (`browser-tour` 3D, `code-evolution`, `data-chart`, `cinema-title`, `collage-nostalgia`, `quote-cinema`), voix-off neurale normalisée EBU R128 (`-16 LUFS`), **transitions FFmpeg `xfade` + `acrossfade`** et **rendu parallèle (`--concurrency 3`) avec cache SHA-256** pour des vidéos de 12 min à 1h+.
- **Moteur Média & Web Explorer Playwright (`packages/media-engine/`, `scripts/capture-web.mjs`)** : navigation et capture en direct de vrais sites web (`https://tailwindcss.com/`, `https://mapper.isinova.site/`) via `playwright-core` (connecté au Chrome système, zéro navigateur dupliqué) ; recherche et lecture de pages, images, vidéos et sons libres avec leur fiche de licence (`packages/mde-web`).
- **Creative & Render Worker (`apps/render-worker`, Node.js)** : lancé à la demande par Rust, exécute Remotion (+ adaptateur optionnel HyperFrames) avec accès complet à GSAP, Motion, Three.js, Lottie, Lucide et Tailwind CSS v4.
- **Serveur MCP (`apps/mcp-server`, TypeScript)** : outils compacts groupés par domaine (`render_mde_project`, `web_search`, `read_webpage`, `capture_webpage`, `search_stock_media`, `download_media`, `render_artistique_video`, `list_voices`, `generate_voiceover`), Resources à la demande, Prompts guidés et validation Zod.
- **Skills (`.agents/skills/`)** : un seul skill pour faire un film, [`mde`](.agents/skills/mde/SKILL.md), avec ses fiches et ses exemples ; `artistique-sdk` pour l'ancien format ; cinq skills sur le logiciel lui-même. Registre : `.agents/skills/registry.json`.

## Structure du Monorepo

```text
motion-design-everything/
├── Cargo.toml                  # Workspace Rust
├── package.json                # Workspace npm
├── crates/                     # Runtime, API, SQLite, Metrics, Analyzer, Worker Host
├── apps/
│   ├── dashboard/              # Interface web locale (React + Vite + Tailwind v4)
│   ├── render-worker/          # Worker Node.js (Remotion / HyperFrames)
│   └── mcp-server/             # Serveur MCP pour agents IA
├── packages/
│   ├── shared-schemas/         # Contrats Zod / JSON partagés
│   ├── video-engine/           # Runtime Remotion commun (GSAP, Three.js, Lottie)
│   ├── scene-library/          # Scènes, transitions et animations réutilisables
│   └── component-registry/     # Composants normalisés + adaptateurs inter-projets
├── .agents/skills/             # Skill MDE, autres skills et registry.json
└── docs/                       # Spécifications, architecture et checklist vivante
```

## Prérequis locaux

- Rust / Cargo (`1.100+`)
- Node.js (`22+` / `24+`) et `npm`
- FFmpeg dans le `PATH`

## Lancement rapide & CI

- **Démarrage local (Windows)** : `.\start-dev.ps1` (options `-Only`, `-DryRun`, `-Detach`).
- **CI principale** : [.github/workflows/ci.yml](.github/workflows/ci.yml) (`cargo fmt`, `cargo clippy -D warnings`, `cargo test`, `eslint`, `typecheck`, `vitest`, `vite build`, smoke test Windows).
- **Contrôle de dérive documentaire** : [.github/workflows/docs-drift.yml](.github/workflows/docs-drift.yml) (`scripts/check-docs-drift.mjs` + `docs/doc-map.json`) — vérifie automatiquement que `README.md` et `docs/*.md` restent synchronisés avec les changements de code significatifs.
- **Avancement** : Phases 0 à 9 complètes et validées (`v0.1.0` prêt pour release Windows via `.github/workflows/release-windows.yml`). Voir [CHANGELOG.md](CHANGELOG.md) et [CONTRIBUTING.md](CONTRIBUTING.md).

## Documentation & Suivi

Point d'entrée principal pour le contexte et l'avancement :
- [Checklist de développement](docs/DEVELOPMENT_CHECKLIST.md)
- [Architecture globale](docs/ARCHITECTURE.md)
- [Modèle de données](docs/DATA_MODEL.md)
- [Spécification MCP](docs/MCP_SPECIFICATION.md)
- [Spécification Skills](docs/SKILLS_SPECIFICATION.md)
- [Plan de performance](docs/PERFORMANCE_PLAN.md)
- [Observabilité & Monitoring](docs/OBSERVABILITY.md)
- [Stratégie documentaire](docs/DOCUMENTATION_STRATEGY.md)
- [Roadmap](docs/ROADMAP.md) & [Plan d'implémentation](docs/IMPLEMENTATION_PLAN.md)


## MDE v5 Agent-First Engine & Hardware Optimization (2026-12)
- **Scene Graph & Frame Timeline** : `packages/artistique/src/{scene-graph,timeline,camera,constraints,backgrounds,sdk}.ts` (composition libre, `CameraRig` 2D/3D, `Constraints Engine`, backgrounds animés + séquences temps réel, SDK 3 niveaux + `defineComponent()`).
- **Performance universelle** : auto-détection encodeur matériel (`h264_qsv`, `h264_nvenc`, `h264_amf`, fallback `libx264`), concurrence adaptative CPU/RAM, priorité `BELOW_NORMAL`, encodage chirurgical des transitions (`trySurgicalTransitionMerge`), cap textures web `2400px`, `optimizeForSpeed: true`.
- **Qualité, Sécurité & MCP** : schémas Zod MDE v4/v5 (`packages/shared-schemas`), QA 4 niveaux (`qa.ts`, `inspect-dom.mjs`, `audit-mp4.mjs`), protection SSRF (`packages/mde-web`), `apply_patch` transactionnel avec rollback, bridge Rust `ms-worker-host` ↔ Artistique et garde `Host`/token dans `ms-api`. Voir `docs/architecture/mde-engine.md` et `docs/architecture/master-step-plan.md`.

## MDE v8 / v9 : le moteur de documentaires longs (2026-12)
- **`packages/mde-core`** : format strict (actes, séquences, scènes, temps forts), calage sur les mots de la voix, compilateur et contrôles.
- **`packages/mde-stage`** : dessin dans Chrome. `"$schema": "mde/v9"` ajoute les décors en plusieurs plans et huit passages d'une idée à l'autre.
- **`packages/mde-qa`** et **`packages/mde-render`** : contrôle des images, puis rendu en morceaux qui reprend où il s'est arrêté.
- **Par le MCP** : `film_check`, `film_preview`, `film_render`.
- Voir [la mise en scène v9](docs/architecture-v8/V9_STAGING.md) et [l'architecture v8](docs/architecture-v8/ARCHITECTURE_V8.md).

## Crédits
MDE a été construit avec l'aide de Claude, ChatGPT, DeepSeek et Antigravity, et grâce à de nombreux projets libres. Nous disons ce que nous avons utilisé, ce que nous avons copié et ce qui nous a inspirés : voir **[CREDITS.md](CREDITS.md)**.
