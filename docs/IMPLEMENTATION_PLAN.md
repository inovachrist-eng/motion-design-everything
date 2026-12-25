# Plan d'Implémentation Détaillé — Motion Studio

| ID | Phase | Objectif | Dépendances | Fichiers principaux | Difficulté | Risques | Critère d'acceptation & Tests |
|---|---|---|---|---|---|---|---|
| `P3-01` | 3 | Socle domaine & sécurité chemins | Phase 2 | `crates/ms-core/` | Moyenne | Path traversal Windows (`\\?\`, symlinks) | Tests unitaires canonicalisation + allowlist |
| `P3-02` | 3 | Base SQLite + migrations SQLx | `P3-01` | `crates/ms-db/` | Moyenne | Verrous SQLite concurrents | Mode WAL activé, tests CRUD + rollback migrations |
| `P3-03` | 3 | API locale Axum + WS + auth | `P3-02` | `crates/ms-api/` | Moyenne | CSRF / DNS rebinding | Tests HTTP CRUD + rejet Origin externe |
| `P3-04` | 3 | Exécutable `MotionStudio.exe` + Tray | `P3-03` | `crates/ms-runtime/` | Élevée | Fermeture propre sans console | Démarrage < 500 ms, ouverture navigateur, arrêt propre |
| `P3-05` | 3 | 1ère instrumentation métriques | `P3-03` | `crates/ms-metrics/` | Faible | Overhead collecte | Endpoint `/api/metrics/live` < 1,5 % CPU |
| `P3-06` | 3 | Dashboard connecté (Workspaces/Projects) | `P3-03` | `apps/dashboard/` | Moyenne | Cohérence design tokens | CRUD fonctionnel dans le navigateur + `npm run build` |
| `P4-01` | 4 | Superviseur Worker Node.js + Job Objects | `P3-04` | `crates/ms-worker-host/` | Élevée | Processus Chromium orphelins | Test kill/annulation sans process résiduel |
| `P4-02` | 4 | Runtime Remotion + GSAP/Three/Lottie | `P4-01` | `packages/video-engine/`, `apps/render-worker/` | Élevée | Compatibilité React 19 / Vite 8 | Prototype rendu frame-exact validé |
| `P4-03` | 4 | Bibliothèque de scènes + profils rendu | `P4-02` | `packages/scene-library/` | Moyenne | Dérive FPS / polices | 2 MP4 dans 2 projets indépendants |
| `P4-04` | 4 | Cache scènes SHA-256 + concat FFmpeg | `P4-03` | `crates/ms-worker-host/` | Moyenne | Incompatibilité flux FFmpeg | Gain temps mesuré sur re-rendu partiel |
| `P5-01` | 5 | Scanner projets externes & BrandKit | `P3-02` | `crates/ms-analyzer/` | Moyenne | Gros dépôts `node_modules` | Scan incrémental par fingerprint < 2s |
| `P5-02` | 5 | Scoring similarité + Registry + Adaptateurs | `P5-01` | `packages/component-registry/` | Élevée | Sur-abstraction | 1 composant partagé entre 2 projets validé |
| `P6-01` | 6 | Serveur MCP compact (noyau) | `P4-03` | `apps/mcp-server/`, `packages/shared-schemas/` | Moyenne | Réponses trop verbeuses | Tests schémas Zod + workflow E2E agent |
| `P6-02` | 6 | 12 Skills progressifs + registre | `P6-01` | `skills/` | Moyenne | Redondance instructions | Validation format + `list_skills`/`get_skill` |
| `P7-01` | 7 | Collecte Windows complète + comparateur | `P3-05`, `P4-04` | `crates/ms-metrics/` | Élevée | GPU hétérogènes | Détection régression RAM/durée sur benchmark |
| `P8-01` | 8 | Dashboard 15 écrans (Bleu/Vert/Noir) | `P7-01` | `apps/dashboard/` | Élevée | Dette UX / responsive | Audit `vision-frontend` ≥ 90/100 |
| `P9-01` | 9 | CI GitHub Actions + Release Windows | `P8-01` | `.github/workflows/` | Moyenne | Lenteur tests vidéo CI | CI verte + artefact `MotionStudio.exe` |
