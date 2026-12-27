# Motion Studio — Checklist Vivante de Développement

> **Rôle de ce fichier** : source de vérité unique du contexte d'avancement. À relire au début de chaque session et à mettre à jour à la fin de chaque étape validée.

## Contexte Actuel
- **Architecture validée** : **Option A** — Daemon Rust `MotionStudio.exe` (System Tray Windows + Axum HTTP/WS/SSE sur `127.0.0.1` + SQLite/SQLx + Windows Job Objects) + Dashboard Web React 19/Vite 8/Tailwind v4 + Worker Node.js managé (Remotion + GSAP + Motion + Three.js + Lottie + Lucide + Tailwind v4 + adaptateur optionnel HyperFrames) + Serveur MCP TypeScript.
- **Dépôt GitHub** : `https://github.com/inovachrist-eng/motion-design-everything.git` (branche `main`).
- **Règle CI obligatoire** : avant de passer à la phase suivante, vérifier systématiquement que les workflows GitHub Actions **`CI`** et **`Docs Drift Check`** sont 100 % verts (`conclusion: success`).
- **Phase active** : **Phases 0 à 9 complètes et validées** — Prêt pour le tag de release `v0.1.0` (en attente de validation utilisateur).

---

## Phase 0 — Audit Complet
- [x] **P0-01** Audit du dépôt local et du dépôt GitHub (`isEmpty: true`, pas de `.git` local).
- [x] **P0-02** Audit de la chaîne d'outils Windows (`rustc 1.100.1`, `node v24.13.0`, `npm 11.10.0`, `ffmpeg 9.1`, `gh`).
- [x] **P0-03** Audit complet du skill `D:\CODAGE\mapper\.agent\skills\vision-frontend` (7 fichiers).
- [x] **P0-04** Étude comparative Option A (Daemon Rust + Web App) vs Option B (Tauri 2) → **Option A validée**.
- [x] **P0-05** Cartographie hybride Rust ↔ Node.js préservant toutes les bibliothèques frontend (`gsap`, `@gsap/react`, `motion`, `three`, `lottie-react`, `lucide-react`, `tailwindcss`, `hyperframes`).

## Phase 1 & 2 — Conception, Planification & Structure Monorepo
- [x] **P1-01** Rédiger `docs/ARCHITECTURE.md` (Option A, pont Rust ↔ Node.js, Design System Bleu/Vert/Noir).
- [x] **P1-02** Rédiger `docs/DATA_MODEL.md` (schéma SQLite, versions immuables, métriques).
- [x] **P1-03** Rédiger `docs/MCP_SPECIFICATION.md` (outils compacts, resources, prompts, sécurité).
- [x] **P1-04** Rédiger `docs/SKILLS_SPECIFICATION.md` (12 skills progressifs + registre).
- [x] **P1-05** Rédiger `docs/PERFORMANCE_PLAN.md` et `docs/OBSERVABILITY.md`.
- [x] **P2-01** Rédiger `docs/DOCUMENTATION_STRATEGY.md`, `docs/doc-map.json`, `docs/ROADMAP.md`, `docs/IMPLEMENTATION_PLAN.md`.
- [x] **P2-02** Mettre en place le Monorepo (Cargo workspace `crates/*` + npm workspaces `apps/*`, `packages/*` + migration `frontend/` → `apps/dashboard/`).
- [x] **P2-03** Vérifier `cargo check --workspace` et `npm run build` dans `apps/dashboard`.
- [x] **P2-04** Premier commit atomique et push sur `origin/main`.

## Phase 3 — Socle Technique (`MotionStudio.exe` + API + SQLite)
- [x] **P3-01** Implémenter `ms-core` (types domaine, config, validation chemins, allowlist, erreurs typées `thiserror`, tests unitaires).
- [x] **P3-02** Implémenter `ms-db` (SQLite + SQLx + migrations `0001_init.sql` Workspaces, Projects, BrandKits, Assets, ProjectHistory, tests in-memory).
- [x] **P3-03** Implémenter `ms-api` (Axum sur `127.0.0.1:PORT`, protection Origin/CSRF, `x-request-id`, erreurs JSON structurées `{code, message}`, CRUD Workspaces/Projects/History, WebSocket `/api/ws`, service statique `apps/dashboard/dist`, tests d'intégration).
- [x] **P3-04** Implémenter `ms-runtime` (`MotionStudio.exe`, System Tray Windows, sans console en release, panic hook `tracing`, arrêt propre, `--headless`).
- [x] **P3-05** Première instrumentation `ms-metrics` (CPU/RAM système + `MotionStudio.exe` + latence/requêtes API, tests unitaires).
- [x] **P3-06** Connecter `apps/dashboard` à l'API Rust (Design System Bleu/Vert/Noir + CRUD Workspaces/Projects/History + WebSocket live + tests Vitest).
- [x] **P3-07 (DevOps)** Ajout de `start-dev.ps1` (inspiré de Mapper), `.github/workflows/ci.yml` (`fmt`, `clippy -D warnings`, `cargo test`, `vitest`, smoke test Windows) et `rustfmt.toml`.
- **Critère de sortie Phase 3** : Validé (`MotionStudio.exe` compilé, smoke test live OK, `cargo test` & `vitest` verts).

## Phase 4 — Moteur Vidéo (Remotion + Worker Node.js + FFmpeg)
- [x] **P4-01** Implémenter `ms-worker-host` (`RenderManager`, cache par hash de scène SHA-256, annulation propre, concaténation FFmpeg).
- [x] **P4-02** Implémenter `packages/video-engine` (BrandKit tokens, bridge GSAP déterministe `syncGsapToFrame`, profils `draft`/`preview`/`production`/`high_quality`).
- [x] **P4-03** Implémenter `packages/scene-library` (4 templates : `hero-title`, `feature-showcase`, `metrics-pulse`, `outro-cta`) + `apps/render-worker` (protocole worker typé).
- [x] **P4-04** Implémenter migration `0002_video_engine.sql` + endpoints API `/videos`, `/scenes`, `/versions`, `/render`, `/jobs`, `/renders` + versions/rendus immuables.
- **Critère de sortie Phase 4** : Validé (2 projets indépendants, 3 MP4 réels vérifiés via `ffprobe`, versions immuables `v1`/`v2` sans écrasement et cache hit validé).

## Phase 5 — Intelligence des Composants
- [x] **P5-01** Implémenter `ms-analyzer` (scan rapide arborescence, `package.json`, tokens CSS/Tailwind, indexation composants React/TSX, fingerprints SHA-256).
- [x] **P5-02** Scoring de similarité multi-critères (`score_components` / `compare_scans`, seuils ≥ 80 % `abstract` / 55–79 % `adapter` / < 55 % `keep_separate`).
- [x] **P5-03** Persistance Registry SQLite (`0003_component_registry.sql` + `ms-db/src/components.rs`) + `packages/component-registry` (adaptateurs BrandKit isolés) + endpoints `/api/projects/{id}/scan`, `/api/components/compare`, `/api/components/registry`.
- **Critère de sortie Phase 5** : Validé (tests multi-projets `SaaS Dark` vs `Ecom Light` avec BrandKits isolés et convergence `SharedButton` ≥ 80 %).

## Phase 6 — Serveur MCP & Skills IA
- [x] **P6-01** Implémenter `apps/mcp-server` (15 outils compacts validés Zod, pagination stricte, sorties JSON minifiées, tests Vitest + CI `verify_mcp`).
- [x] **P6-02** Exposer MCP Resources (`motion://skills/registry`) et MCP Prompts (`produce-video-from-project`).
- [x] **P6-03** Rédiger les 12 Skills progressifs dans `skills/*/SKILL.md` et activer `skills/registry.json` + passe `impeccable` (`clarify` + `polish`) sur `apps/dashboard`.
- **Critère de sortie Phase 6** : Validé (MCP + 12 Skills testés + Studio localhost poli pour usage humain).

## Phase 7 — Observabilité Avancée & Optimisation
- [x] **P7-01** Collecte système Windows + ring buffer en mémoire (`ms-metrics`) + rétention SQLite (`0004_observability.sql` + `ms-db/src/metrics.rs`).
- [x] **P7-02** Comparateur de rendus (`compare_renders`), détection de régressions (> 20 % durée/RAM, > 30 % taille) et assistant d'optimisation (`generate_recommendations`, `/api/videos/{id}/compare`, `/api/recommendations`, outils MCP `compare_performance` & `generate_optimization_report`).
- **Critère de sortie Phase 7** : Validé (test unitaire prouvant la détection d'une régression +60 % durée / +40 % RAM et la génération de 2 recommandations justifiées).

## Phase 8 — Dashboard Complet
- [x] **P8-01** Vues opérationnelles connectées au runtime Rust : Studio & Projets (Workspaces, Projets, Vidéos, Scènes, Rendus MP4, Historique), Composants partagés & Comparateur inter-projets, Monitoring Ring Buffer & Recommandations, Agents IA & MCP (copie config stdio).
- [x] **P8-02** Discipline `vision-frontend` + `impeccable` (`clarify` + `polish`) : palette Bleu/Vert/Noir, `tabular-nums`, `lucide-react`, modales accessibles (`Échap`), zéro données fictives.

## Phase 9 — Qualité, CI/CD & Release Windows
- [x] **P9-01** GitHub Actions CI complet (`verify_rust`, `verify_dashboard`, `verify_mcp`, `smoke_runtime_windows`) + `Docs Drift Check` + `CHANGELOG.md` + `CONTRIBUTING.md`.
- [x] **P9-02** Workflow `.github/workflows/release-windows.yml` (packaging `MotionStudio-windows-x64.zip` + `SHA256SUMS.txt`). Tag `v0.1.0` en attente de validation utilisateur (Règle 10).

## Phase 10 — V3 Upgrade (Voix Neurale Humaine & SDK `@motion-studio/artistique`)
- [x] **V3-01** Synthèse vocale neurale humaine (`msedge-tts`, 40+ langues gratuites) + fallback offline + API externe OpenAI/ElevenLabs + refonte UI `/voice`.
- [x] **V3-02** SDK `@motion-studio/artistique` (`packages/artistique/`) : Tailwind CSS v4 offline, icônes Lucide SVG, GSAP auto, thèmes `light-editorial` (`#FFFFFF`) et `dark-studio`.
- [x] **V3-03** Moteur de rendu chunked SHA-256 (`scripts/render-artistique.mjs`) pour vidéos longues (2 min → 1h+) + outil MCP `render_artistique_video` + skill `artistique-sdk`.

## Phase 11 — V4 Cinematic Documentary Engine (`.mde.json` + Playwright + 3D Tailwind v4)
- [x] **V4-01** Format `.mde.json` avec Injection de Dépendances sécurisée (`packages/artistique/src/resolver.ts`), 8 layouts documentaires 3D Tailwind v4 (`browser-tour`, `code-evolution`, `data-chart`, `cinema-title`, `collage-nostalgia`, `quote-cinema`).
- [x] **V4-02** Moteur média léger (`packages/media-engine`, `scripts/capture-web.mjs` via `playwright-core`, `scripts/search-stock-media.mjs`) + outils MCP `capture_webpage`, `search_stock_media`, `render_mde_project`.
- [x] **V4-03** Moteur de rendu parallèle (`--concurrency 3`, pipe JPEG q=92, audio EBU R128 `-16 LUFS`, transitions FFmpeg `xfade` + `acrossfade`) + skill `documentary-director`.
- [x] **V4-04** Pilote documentaire Tailwind CSS (`productions/tailwind-documentary/tailwind-doc.mde.json`) produit via MCP avec captures Playwright réelles (`tailwindcss.com`, `mapper.isinova.site`).


## MDE v5 Agent-First & Optimisations Matérielles
- [x] Steps 1 à 10 du Master Plan (`docs/architecture/master-step-plan.md`) implémentés et vérifiés (30+ tests Vitest, Rust `ms-worker-host` + `ms-api` validés).
- [x] Auto-détection encodeur matériel (`h264_qsv`/`h264_nvenc`/`h264_amf`/`libx264`), cap capture web `2400px`, `optimizeForSpeed: true`.
- [x] Suivi détaillé maintenu dans `checklist.md`.
