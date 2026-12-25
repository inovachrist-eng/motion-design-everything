# Changelog

Toutes les modifications notables de **Motion Studio** sont documentées dans ce fichier.

## [0.1.0] - 2026-12-25

### Ajouté
- **Runtime Windows Rust (`MotionStudio.exe`)** : daemon léger sans console en release, System Tray Windows, API locale Axum (`127.0.0.1:4789`), WebSocket temps réel, garde anti-CSRF `Origin`, `x-request-id` et erreurs JSON structurées.
- **Persistance SQLite (SQLx + WAL)** : Workspaces, Projects, BrandKits, Assets, Videos, Scenes, Versions immuables, Jobs, Renders immuables, SharedComponents, ComponentAdapters et OptimizationRecommendations.
- **Moteur Vidéo Hybride** : `ms-worker-host` (cache par hash SHA-256 de scène, concaténation FFmpeg `-c copy`, annulation propre) + `packages/video-engine` (BrandKit, bridge GSAP) + `packages/scene-library` (4 templates).
- **Intelligence Composants** : `ms-analyzer` (scan externe, empreinte SHA-256, extraction tokens CSS/Tailwind, scoring multi-critères 0–100) + `packages/component-registry`.
- **Serveur MCP & 12 Skills IA** : `apps/mcp-server` (17 outils compacts validés Zod, pagination, Resources, Prompts) et 12 Skills progressifs dans `skills/`.
- **Observabilité Avancée** : ring buffer métriques Windows, comparateur de rendus V(n-1) vs V(n), détection automatique de régressions et recommandations chiffrées.
- **Dashboard Web (Bleu / Vert / Noir)** : interface React 19 + Vite 8 + Tailwind v4 polie via `impeccable` (Studio & Projets, Composants, Monitoring, Agents IA & MCP).
- **DevOps & CI/CD** : `start-dev.ps1`, CI GitHub Actions (`verify_rust`, `verify_dashboard`, `verify_mcp`, `smoke_runtime_windows`), `Docs Drift Check` et `Release Windows`.
