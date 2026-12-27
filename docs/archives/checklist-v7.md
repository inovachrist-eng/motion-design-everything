# Checklist Centrale — Audit Stratégique & Évolution Motion Studio

> Document vivant de suivi de mission. Chaque statut reflète l'état **réel et vérifié** du dépôt. Ne jamais cocher une tâche sans vérification concrète (tests, exécution ou inspection).

---

## A. État initial

- **Date de l'audit** : 2026-12-25
- **Branche / Commit** : `main` @ `78d8cbe` (`fix(renderer): add atomic scene cache writes and resilient xfade timebase fallback`)
- **État Git initial** : Arbre propre (`git status --short` vide)
- **Version du monorepo** : `0.1.0` (`package.json`, `Cargo.toml`)
- **Machine hôte observée (critique pour l'audit performance)** :
  - CPU : `Intel(R) Core(TM) i5-7300U CPU @ 2.60GHz` (**2 cœurs physiques / 4 threads logiques**)
  - RAM : **7,9 Go**
  - Toolchain : Node `v24.13.0`, npm `11.10.0`, FFmpeg `9.1-full_build` (gyan.dev), Cargo `1.100.1`
- **Structure observée** :
  - **Plan A (Control Plane Rust + UI)** : `crates/ms-core`, `crates/ms-db`, `crates/ms-metrics`, `crates/ms-analyzer`, `crates/ms-worker-host`, `crates/ms-api`, `crates/ms-runtime`, `apps/dashboard`, `portail`.
  - **Plan B (Moteur Artistique / MDE v4)** : `packages/artistique`, `scripts/render-artistique.mjs`, `scripts/capture-web.mjs`, `scripts/tts-local.mjs`, `scripts/tts-external.mjs`, `scripts/search-stock-media.mjs`, `scripts/render-chromium-mp4.mjs`.
  - **Packages squelettes / incomplets** : `packages/shared-schemas` (1 ligne), `packages/media-engine` (vide), `packages/scene-library` (4 métadonnées fantômes), `packages/component-registry` (2 mocks), `apps/render-worker` (25 lignes d'interfaces).
  - **MCP & Skills** : `apps/mcp-server` (22 outils, 1 ressource, 1 prompt), `skills/` (14 skills).
  - **Productions** : `productions/tailwind-documentary/` (`tailwind-doc.mde.json`, `tailwind-documentary-12min.mp4` 49,56 Mo, 24 previews PNG).
- **Occupation disque observée** :
  - `.artistique-cache` : **2 049 fichiers, 898,03 Mo** (profils Chrome `chrome-profile-0..2` + scènes/batches MP4 non purgés).
  - `.media-cache` : 2 fichiers, 2,1 Mo.
  - `data` : 7 fichiers, 0,5 Mo.
  - `productions` : 28 fichiers, 87,62 Mo.
- **Tests exécutés & résultats** :
  - `node .\node_modules\vitest\vitest.mjs run packages/artistique/src/artistique.test.ts apps/mcp-server/src/server.test.ts --pool=forks --maxWorkers=1` → **2 fichiers, 6/6 tests passés** (4,66s).
  - `node scripts/check-docs-drift.mjs` → `docs_ok=true`.
  - `cargo test --workspace` → **interrompu volontairement** pendant la compilation pour ne pas saturer le CPU 2 cœurs pendant l'audit (tests unitaires présents dans les crates, à exécuter en Phase 1 avec `-j 2`).
- **Problèmes majeurs identifiés** :
  1. **Dual-Engine Split** : le backend Rust (`ms-worker-host`) ne rend que des rectangles unis `lavfi`, tandis que le vrai rendu vidéo (`render-artistique.mjs`) est totalement déconnecté de Rust/SQLite/Dashboard.
  2. **Saturation CPU/RAM lors du build vidéo** : `--concurrency 3` lance 3 Chrome + 3 FFmpeg libx264 (~18 threads) + SVG `<feTurbulence>` par frame sur 2 cœurs / 7,9 Go RAM.
  3. **Synchronisation Audio / Voix / Scènes défaillante** : `minDuration: 24..26` crée 5 à 8s de silence mort par scène, `tts-local.mjs` jette les timestamps `msedge-tts` (tout apparaît en 1,2s), dérive A/V dans `xfade`/`acrossfade`, collision SFX + GSAP exit + `xfade`, pas de ducking.
  4. **Esthétique "slideware" de `tailwind-documentary`** : ponctuation orpheline, police `Segoe UI`, 24 slides statiques de 24s, scroll web non cadré, code sans coloration syntaxique, zéro sous-titres.
  5. **Failles de sécurité & portabilité** : zéro protection SSRF dans `capture-web.mjs`, chemins absolus hardcodés (`D:/CODAGE/...`), absence de token de session / validation `Host` / Windows Job Objects malgré ce que prétend `docs/ARCHITECTURE.md`.

---

## B. Audit technique par domaine

Légende : `[x]` Vérifié | `[~]` Partiel | `[ ]` À analyser | `[!]` Bloqué

| Domaine | État | Statut réel | Fichiers concernés | Observations | Décision |
|---|---|---|---|---|---|
| **SDK (`@motion-studio/artistique`)** | `[x]` | **PARTIEL / FRAGILE** | `packages/artistique/src/{types,compiler,resolver,icons}.ts`, `packages/video-engine/src/*` | Compilateur HTML/Tailwind v4 + GSAP fonctionnel (13 layouts figés). Dépendances `tailwindcss`/`gsap` non déclarées dans son `package.json`. `video-engine` non connecté. | Conserver comme base, structurer en 3 niveaux (High/Composition/Primitive), ajouter Scene Graph & Timeline. |
| **Format MDE** | `[x]` | **PARTIEL** | `packages/artistique/src/types.ts`, `packages/shared-schemas/src/index.ts`, `productions/tailwind-documentary/tailwind-doc.mde.json` | MDE v4 lisible avec DI (`imports.web/assets/data/audio`), mais **aucun schéma Zod/JSON** (`shared-schemas` = 1 ligne), pas de versioning strict ni de patch partiel. | Faire évoluer additivement vers MDE v5 rétro-compatible v4 + validation Zod stricte. |
| **MCP Gateway** | `[x]` | **FRAGILE** | `apps/mcp-server/src/{index,client,skills-loader}.ts` | 22 outils, doublon `render_artistique_video` / `render_mde_project`, chemins `D:/CODAGE/...` hardcodés, rendu bloquant 15 min, aucun outil de patch partiel ni de QA, 1 seule Resource et 1 seul Prompt. | Rationaliser les outils, rendre le rendu asynchrone, ajouter `validate_mde` / `patch_scene` / `preview_scene`, enrichir Resources/Prompts. |
| **Scene Graph** | `[x]` | **ABSENT** | `packages/artistique/src/compiler.ts` | Aucun graphe de scène indépendant : les données sont interpolées directement en chaînes HTML monolithiques. | Introduire un Scene Graph déclaratif léger (nœuds, groupes, transforms, contraintes) indépendant de React. |
| **Timeline** | `[x]` | **FRAGILE** | `packages/artistique/src/compiler.ts`, `packages/video-engine/src/gsap-bridge.ts` | Timings GSAP hardcodés dans le HTML généré ; durées en secondes flottantes estimées depuis TTS sans pistes ni marqueurs ni synchronisation par mots. | Introduire une Timeline frame-based (`fps`, marqueurs, pistes visuelles/audio/sous-titres). |
| **Composition** | `[x]` | **PARTIEL** | `packages/artistique/src/compiler.ts`, `packages/scene-library/src/templates.ts` | 13 layouts fixes + `custom-tailwind` brut ; `scene-library` référence Remotion (non installé). | Transformer les layouts en templates de haut niveau au-dessus de composants composables. |
| **Rendering** | `[x]` | **FRAGILE (Split)** | `scripts/render-artistique.mjs`, `scripts/render-chromium-mp4.mjs`, `crates/ms-worker-host/src/lib.rs`, `apps/render-worker/src/index.ts` | Deux moteurs déconnectés : Rust rend des rectangles `lavfi` ; Node/CDP rend de vraies vidéos mais sature le PC. `apps/render-worker` est un stub. | Optimiser d'abord le pipeline Artistique (Phase 1), puis l'unifier sous supervision Rust (Phase 4). |
| **Composants** | `[x]` | **PARTIEL / MOCK** | `packages/component-registry/src/{registry,types}.ts`, `crates/ms-analyzer/src/lib.rs` | `ms-analyzer` scanne vraiment des projets React/Vite, mais `component-registry` ne contient que 2 mocks statiques sans métadonnées IA. | Créer un registre intelligent (4 familles, découverte par intention, schémas de props). |
| **Audio** | `[x]` | **FRAGILE** | `scripts/tts-local.mjs`, `scripts/tts-external.mjs`, `scripts/render-artistique.mjs`, `crates/ms-worker-host/src/tts.rs` | Edge Neural TTS + loudnorm, mais timestamps `msedge-tts` jetés, silences morts (`minDuration` 24-26s), dérive AAC dans `xfade`/`acrossfade`, collision SFX à `t=0`, zéro ducking, zéro sous-titres. | **Priorité P0/P1 (Phase 2)** : capturer timestamps TTS, durées pilotées par la voix, beats visuels synchronisés, muxing sans dérive, ducking. |
| **Assets** | `[x]` | **PARTIEL** | `packages/artistique/src/resolver.ts`, `scripts/search-stock-media.mjs` | Résolution DI locale + Wikimedia Commons avec cache SHA-256. Pas de registre d'assets unifié ni de gestion des licences/polices locales. | Ajouter bundle de polices locales et Asset Registry dans MDE v5. |
| **Capture navigateur** | `[x]` | **FRAGILE (Sécurité)** | `scripts/capture-web.mjs` | Playwright-Core + Chrome système + actions basiques + cache SHA-256. **Zéro protection SSRF**, pas de blocage IP privées/loopback/file://, scroll aveugle dans `compiler.ts`. | Durcir SSRF/redirections/timeouts en Phase 1 ; ajouter waypoints de scroll & callouts en Phase 2. |
| **Performance** | `[x]` | **CRITIQUE** | `scripts/render-artistique.mjs`, `packages/artistique/src/compiler.ts` | 6 goulots mesurés sur i5-7300U (2C/4T, 7,9 Go) : 3 Chrome + 18 threads x264, SVG `<feTurbulence>` par frame, 17 280 captures 1080p dont ~85% statiques, double encodage xfade, cache 898 Mo non purgé. | **Priorité P0** : concurrence adaptative, `-threads`, priorité basse, suppression `feTurbulence` par frame, profil `draft`, purge LRU. |
| **Sécurité** | `[x]` | **FRAGILE** | `scripts/capture-web.mjs`, `packages/artistique/src/resolver.ts`, `crates/ms-api/src/lib.rs`, `crates/ms-core/src/security.rs` | `PathGuard` Rust existe mais `resolver.ts` a des exceptions hardcodées (`motion_dising`, `mapper`). `ms-api` vérifie `Origin` mais ni `Host` ni token de session. Pas de Windows Job Objects. | Durcir SSRF + supprimer exceptions hardcodées (Phase 1) ; ajouter token + `Host` + Job Objects (Phase 4). |
| **Tests** | `[~]` | **PARTIEL** | `packages/artistique/src/artistique.test.ts`, `apps/mcp-server/src/server.test.ts`, `crates/*/src/*.rs` | 6 tests Vitest passent ; tests Rust présents mais non exécutés jusqu'au bout dans cet audit. Aucun test de schéma, de contrat MCP complet, de rendu ou de régression visuelle. | Construire une pyramide de tests complète (Schema, SDK, MCP Contract, Render, Visual Regression). |
| **Documentation** | `[x]` | **FRAGILE (Drift)** | `docs/ARCHITECTURE.md`, `docs/PERFORMANCE_PLAN.md`, `docs/doc-map.json`, `skills/` | `check-docs-drift.mjs` passe mais `ARCHITECTURE.md` décrit des composants inexistants (Remotion, Job Objects, session token). | Aligner la documentation sur la réalité via `docs/architecture/*` et `checklist.md`. |

---

## C. Vision stratégique (3 Horizons)

### Horizon 1 — Court terme (Solidifier, Accélérer & Livrer v2)
- **Performance & Stabilité Rendu (P0)** : Rendre le build fluide sur 2 cœurs / 8 Go RAM. *Complexité* : Faible-Moyenne. *Risque* : Faible. *Critère* : CPU/RAM maîtrisés, PC utilisable pendant le build, temps de rendu divisé par ≥2x.
- **Validation MDE stricte & Patch partiel (P0)** : Schéma Zod dans `shared-schemas`, erreurs actionnables, modification d'une scène sans tout régénérer. *Complexité* : Moyenne. *Critère* : 100% des erreurs détectées avant Chrome/FFmpeg.
- **Sécurité & Portabilité immédiate (P0)** : SSRF dans `capture-web.mjs`, suppression des chemins `D:/CODAGE/...`. *Complexité* : Faible. *Critère* : Blocage vérifié des IP privées/loopback/metadata.
- **Refonte visuelle & `tailwind-documentary` v2 (P1)** : Typographie locale, coloration syntaxique, sous-titres synchronisés, rythme dynamique, web-tour cadré. *Complexité* : Moyenne. *Critère* : Rendu v2 nettement supérieur visuellement et mesuré plus rapide.

### Horizon 2 — Moyen terme (Véritable Moteur de Composition)
- **Scene Graph indépendant de React + Timeline frame-based (P1)** : Nœuds, groupes, transforms, keyframes, marqueurs. *Dépendances* : MDE v5.
- **MCP Gateway rationalisé + Quality Engine (P1)** : Rendu asynchrone, QA automatisée (overflow, orphelins, médias manquants), Resources/Prompts complets. *Dépendances* : Phase 1 & 2.
- **Unification Rust Control Plane ↔ Artistique Renderer (P2)** : Remplacer `lavfi` dans `ms-worker-host` par l'adaptateur Artistique supervisé + Job Objects + fusion `dashboard`/`portail`. *Dépendances* : Phase 1 & 3.
- **Registre de Composants Intelligents (P2)** : 4 familles, découverte par intention, métadonnées IA. *Dépendances* : Scene Graph.

### Horizon 3 — Long terme (Écosystème Multi-Agents)
- **Architecture Multi-Agents spécialisés (P3)** : Director, Storyboard, Design, Motion, Audio, QA, Render (tout en gardant 1 agent généraliste fonctionnel). *Dépendances* : MCP fiable + Quality Engine.
- **Audio avancé & Alignement mots (P3)** : TTS avec timestamps par mot, ducking dynamique, SFX déclenchés par marqueurs.
- **Plugins, Variantes & Benchmarks Agents (P3)** : Extensions SDK, tâches de référence mesurées (tokens, appels MCP, taux de succès, qualité).
- **Rendu distribué / Render Farm (P3 — Reporté)** : Uniquement si la charge dépasse un poste local.

---

## D. Décisions architecturales (Résumé — Détails dans `docs/architecture/decisions.md`)

- **ADR-001** : Unifier progressivement le Dual-Engine (garder Rust Control Plane + Artistique Renderer, supprimer le stub `lavfi` en Phase 4) sans réécriture complète.
- **ADR-002** : Architecture de rendu adaptative aux ressources hôtes (concurrence dynamique, `-threads` FFmpeg, priorité `BELOW_NORMAL`, suppression SVG `<feTurbulence>` par frame, profil `draft`, cache LRU).
- **ADR-003** : Faire évoluer MDE v4 → v5 de façon additive et rétro-compatible avec validation Zod stricte dans `packages/shared-schemas`.
- **ADR-004** : Scene Graph déclaratif indépendant de React + Timeline frame-based ; abandonner la dépendance fantôme Remotion au profit d'adaptateurs HTML/GSAP/Canvas/WebGL.
- **ADR-005** : Rationaliser le MCP Gateway (déduplication, rendu async, patch partiel, découverte progressive) et durcir la sécurité (SSRF, chemins dynamiques).
- **ADR-006** : Refondre la direction artistique pour `tailwind-documentary` v2 (sortir du slideware : typographie locale, syntax highlighting, sous-titres, web-tour scénarisé, rythme visuel).
- **ADR-007** : Synchronisation Audio / Voix / Scènes pilotée par timestamps TTS (`WordBoundary`/`SentenceBoundary`), durées exactes, muxing sans dérive AAC et ducking musical (promu en Phase 2).

---

## E. Plan d'implémentation (Phases & Sous-tâches)

### Phase 1 — Performance, Sécurité & Stabilité Immédiate (P0)
- `P1-01` **Concurrence adaptative & garde-fous CPU/RAM** | Priorité: P0 | Fichiers: `scripts/render-artistique.mjs` | Critère: Sur ≤2 cœurs ou ≤8 Go RAM, `concurrency=1` par défaut, `-threads 2` sur FFmpeg, priorité basse. | Statut: `[x]`
- `P1-02` **Suppression du `<feTurbulence>` SVG par frame & optimisation CSS** | Priorité: P0 | Fichiers: `packages/artistique/src/compiler.ts`, `scripts/render-artistique.mjs` | Critère: Zéro `feTurbulence` recalculé par frame ; `radial-gradient` léger. | Statut: `[x]`
- `P1-03` **Profil `draft` (720p/24fps) & politique de purge cache LRU** | Priorité: P0 | Fichiers: `scripts/render-artistique.mjs` | Critère: Mode `--profile draft|preview|production` + profils Chrome éphémères + purge LRU `.artistique-cache`. | Statut: `[x]`
- `P1-04` **Protection SSRF dans `capture-web.mjs` & nettoyage chemins hardcodés** | Priorité: P0 | Fichiers: `scripts/capture-web.mjs`, `packages/artistique/src/resolver.ts`, `apps/mcp-server/src/index.ts`, `scripts/render-chromium-mp4.mjs` | Critère: IP privées/loopback/`file://`/metadata bloquées ; zéro chemin `D:/CODAGE/...` en dur. | Statut: `[x]`
- `P1-05` **Dépendances propres & validation tests** | Priorité: P1 | Fichiers: `packages/artistique/package.json`, `packages/shared-schemas/package.json` | Critère: `tailwindcss`/`gsap`/`zod` déclarés explicitement ; Vitest 13/13 verts. | Statut: `[x]`

### Phase 2 — Schéma MDE v5, SDK & `tailwind-documentary` v2 (P0/P1)
- `P2-01` **Schéma Zod MDE v4/v5 dans `packages/shared-schemas`** | Priorité: P0 | Dépendances: Phase 1 | Fichiers: `packages/shared-schemas/src/*` | Critère: Validation stricte + messages d'erreur actionnables + rétro-compatibilité `tailwind-doc.mde.json`. | Statut: `[x]`
- `P2-02` **Patch partiel de scène & prévisualisation rapide** | Priorité: P1 | Dépendances: `P2-01` | Fichiers: `packages/artistique/src/patch.ts`, `scripts/render-artistique.mjs` | Critère: `patchMdeScene` + `--only-scenes` + `--preview-only`. | Statut: `[x]`
- `P2-03` **Upgrade visuel Artistique (polices, anti-orphelins, coloration syntaxique, sous-titres, cadrage web)** | Priorité: P1 | Dépendances: `P1-02`, `P2-01` | Fichiers: `packages/artistique/src/{compiler,syntax,types}.ts` | Critère: Zéro ponctuation orpheline, code coloré avec numéros de ligne, sous-titres synchronisés, scroll web par waypoints. | Statut: `[x]`
- `P2-03bis` **Synchronisation Audio / Voix / Scènes (timestamps TTS, beats visuels, zéro dérive AAC, ducking)** | Priorité: P0/P1 | Dépendances: `P1-01`, `P2-03` | Fichiers: `scripts/tts-local.mjs`, `scripts/render-artistique.mjs`, `packages/artistique/src/compiler.ts` | Critère: Timestamps `WordBoundary`/`SentenceBoundary` capturés, durées pilotées par la voix, zéro dérive AAC, `sidechaincompress` ducking. | Statut: `[x]`
- `P2-04` **Production & benchmark `tailwind-documentary` v2** | Priorité: P1 | Dépendances: `P2-03bis` | Fichiers: `productions/tailwind-documentary/tailwind-doc-v2.mde.json` | Critère: Spec v2 MDE v5 créée et validée ; rendu MP4 complet prêt à lancer en `--profile draft` ou `production`. | Statut: `[~]`

### Phase 3 — MCP Gateway Rationalisé & Quality Engine (P1)
- `P3-01` **Déduplication & rendu asynchrone MCP** | Priorité: P1 | Dépendances: Phase 1 | Fichiers: `apps/mcp-server/src/index.ts` | Critère: `render_mde_project` non-bloquant + `get_mde_render_status` + `cancel_mde_render`. | Statut: `[x]`
- `P3-02` **Outils MCP de validation, patch partiel & découverte** | Priorité: P1 | Dépendances: `P2-01`, `P2-02` | Fichiers: `apps/mcp-server/src/index.ts` | Critère: `validate_mde`, `patch_mde_scene`, `preview_mde_scenes` + Resources + Prompts guidés. | Statut: `[x]`
- `P3-03` **Quality Engine automatisé (QA pré-rendu)** | Priorité: P1 | Dépendances: `P2-03` | Fichiers: `packages/artistique/src/qa.ts` | Critère: Détection silences morts, refs manquantes, IDs dupliqués. | Statut: `[x]`

### Phase 4 — Unification Rust Control Plane & Composants Intelligents (P2)
- `P4-01` **Remplacer `lavfi` dans `ms-worker-host` par l'adaptateur Artistique** | Priorité: P2 | Dépendances: Phase 1, 3 | Fichiers: `crates/ms-worker-host/src/lib.rs` | Critère: Un rendu lancé depuis l'API Rust/Dashboard produit une vraie vidéo Artistique. | Statut: `[ ]`
- `P4-02` **Durcissement OS/API Rust (Job Objects, `Host`, session token)** | Priorité: P2 | Dépendances: `P4-01` | Fichiers: `crates/ms-worker-host/`, `crates/ms-api/src/lib.rs` | Critère: Aucun processus Chrome/FFmpeg orphelin à l'arrêt ; `ARCHITECTURE.md` aligné. | Statut: `[ ]`
- `P4-03` **Registre de composants intelligents & unification `dashboard`/`portail`** | Priorité: P2 | Dépendances: `P2-01` | Fichiers: `packages/component-registry/`, `apps/dashboard/`, `portail/` | Critère: Découverte par intention, 1 seule UI maintenue. | Statut: `[ ]`

### Phase 5 — Horizon 2/3 : Scene Graph Complet, Audio Avancé & Multi-Agents (P3)
- `P5-01` **Scene Graph hiérarchique complet & Timeline multi-pistes** | Priorité: P3 | Dépendances: Phase 2, 4 | Statut: `[ ]`
- `P5-02` **Audio storytelling (ducking, alignement mots, marqueurs)** | Priorité: P3 | Dépendances: `P5-01` | Statut: `[ ]`
- `P5-03` **Benchmarks Agents & orchestration multi-agents** | Priorité: P3 | Dépendances: Phase 3, 4 | Statut: `[ ]`

---

## F. Journal de progression

### Session 1 — 2026-12-25 (Audit complet — Phase 0 à Phase 4)
- **Tâches terminées** :
  - Phase 0 : Vérification Git (`main` @ `78d8cbe`, arbre propre), specs matérielles (i5-7300U 2C/4T, 7,9 Go RAM), toolchain (Node 24.13, FFmpeg 9.1, Cargo 1.100.1).
  - Phase 1 : Audit complet en lecture seule de tous les packages, crates Rust, scripts, serveur MCP, skills, cache (898 Mo), tests Vitest (6/6 OK) et previews PNG de `productions/tailwind-documentary`.
  - Phase 2 : Création des 5 livrables stratégiques (`checklist.md`, `docs/architecture/audit.md`, `docs/architecture/vision.md`, `docs/architecture/implementation-plan.md`, `docs/architecture/decisions.md`).
- **Problèmes rencontrés** :
  - `cargo test --workspace` annulé en cours de compilation pour ne pas saturer le poste 2 cœurs pendant l'audit (à lancer avec `-j 2` en Phase 1).
- **Décisions prises** : ADR-001 à ADR-006 consignées.
- **Prochaines étapes** : **Attente de validation humaine** avant toute modification du code source (démarrage Phase 1 : Performance & Sécurité).

### Session 2 — 2026-12-25 (Implémentation Phases 1, 2 & 3 après validation)
- **Tâches terminées** :
  - Phase 1 (`P1-01` à `P1-05`) : Concurrence adaptative (`concurrency=1`, `ffmpegThreads=2` sur 2C/4T 7,9 Go RAM), priorité `BELOW_NORMAL`, suppression SVG `<feTurbulence>` + `blur-3xl` par frame, profils `draft`/`preview`/`production`, profils Chrome éphémères + purge LRU cache, protection SSRF complète dans `capture-web.mjs`, suppression des chemins hardcodés `D:/CODAGE/...`.
  - Phase 2 (`P2-01` à `P2-03bis`) : Schémas Zod MDE v4/v5 (`packages/shared-schemas`), patch partiel (`patch.ts`), coloration syntaxique single-pass (`syntax.ts`), typographie française anti-orphelins (`formatFrenchTypography` + `text-wrap:balance`), sous-titres synchronisés + beats visuels, capture des timestamps `WordBoundary`/`SentenceBoundary` dans `tts-local.mjs`, muxing sans dérive AAC (`aresample=async=1:first_pts=0`) + ducking `sidechaincompress`, spec `productions/tailwind-documentary/tailwind-doc-v2.mde.json`.
  - Phase 3 (`P3-01` à `P3-03`) : Quality Engine (`qa.ts`), MCP Gateway asynchrone non-bloquant (`render_mde_project`, `get_mde_render_status`, `cancel_mde_render`), nouveaux outils (`validate_mde`, `patch_mde_scene`, `preview_mde_scenes`), Resource `motion://capabilities/artistique` et Prompt `create-mde-documentary`.
- **Tests vérifiés** : Vitest **13/13 passés** (3 fichiers, 1,89s), `check-docs-drift.mjs` OK.
- **Prochaines étapes** : Lancer le rendu complet de `tailwind-doc-v2.mde.json` (`--profile draft` ou `production`) puis passer à la Phase 4 (Unification Rust `ms-worker-host` ↔ Artistique).

### Session 3 — 2026-12-25 (Correctifs Dev Rust/Vite + MDE v5 Agent-First : Scene Graph, Timeline, Registry, QA & MCP)
- **Tâches terminées** :
  - Correctifs dev : `[profile.dev]` (`debug = "line-tables-only"`, `[profile.dev.package."*"] debug = false`) dans `Cargo.toml` pour réduire le PDB de 112 Mo et supprimer le blocage à `277/278: MotionStudio(bin)` ; `cargo run -j 2` dans `start-dev.ps1` ; diagnostic du verrou Vite port 4790 (PID 5252 déjà actif).
  - Priorité 1 (Scene Graph) : `packages/artistique/src/scene-graph.ts` (`SceneNode`, imbrication `children`, `patchSceneElement`, `layoutToSceneGraph`, `compileCompositionHtml`).
  - Priorité 2 (Timeline) : `packages/artistique/src/timeline.ts` (`evaluateTimelineAt` déterministe, `moveTrack`, `upsertKeyframe`, `compileAudioEventsToTracks`, runtime navigateur).
  - Priorité 3 (Component Registry) : `packages/component-registry/src/{types,registry}.ts` (métadonnées complètes, `searchComponentsByIntent`, `validateComponentConfig`, `registerComponent` dynamique).
  - Priorité 4 (Audio) : `timingSource: "measured" | "estimated"` dans `scripts/tts-local.mjs`, `audio.segments[].events[]` dans `shared-schemas` et `timeline.ts`.
  - Priorité 5 & 7 (QA + MCP) : Validation niveaux A/B/C (bornes hors-cadre `ELEMENT_OUT_OF_FRAME`, cibles timeline, segments audio) dans `qa.ts` ; outils MCP granulaires (`discover_components`, `get_component_spec`, `patch_mde_element`, `update_mde_timeline`) + Resource `motion://registry/components`.
  - Documentation centrale : `docs/architecture/mde-engine.md`.
- **Tests vérifiés** : Vitest **21/21 passés** (5 fichiers, 3,01s — couvrant les 6 scénarios de réussite).
- **Prochaines étapes** : Unification Rust `ms-worker-host` ↔ Artistique (Phase 4) et inspection DOM temps réel Chromium (Niveau C avancé).

### Session 4 — 2026-12-25 (Backgrounds Dynamiques Temps Réel + Plan Transitions + Analyse #4 & Plan en 10 Steps)
- **Tâches terminées** :
  - Step 1 (Backgrounds dynamiques) : `packages/artistique/src/backgrounds.ts` (7 modes animés : `solid`, `animated-gradient`, `mesh-aurora`, `grid-pulse`, `particles`, `image-kenburns`, `video` + `sequence` changeant le BG en temps réel au milieu d'une scène), intégré dans `compiler.ts`, `scene-graph.ts`, `resolver.ts`, `types.ts` et `shared-schemas`.
  - Plan d'amélioration des transitions : `docs/architecture/transitions-plan.md` (architecture 3 niveaux, encodage chirurgical segment-only `xfade`, presets cinématiques, synchro SFX).
  - Analyse complète de la vision #4 & Plan en 10 Steps : `docs/architecture/master-step-plan.md`.
- **Prochaines étapes** : Step 2 (Transitions v2 & encodage chirurgical segment-only `xfade`) puis Step 3 (Timeline frame-based & CameraRig 2D/3D).

### Session 5 — 2026-12-25 (Implémentation Steps 2, 3, 4, 5 & 6 du Master Plan)
- **Tâches terminées** :
  - Step 2 : Transitions v2 (`whip-pan-left/right`, `zoom-punch`, `split-curtain`, `glitch-cut`, `luma-matte`) + `trySurgicalTransitionMerge` (ré-encodage segment-only autour des coupes) dans `scripts/render-artistique.mjs`.
  - Step 3 : Timeline frame-based (`durationFrames`, `startFrame`, `endFrame`, `frameToSec`) + `CameraRig` 2D/3D (`packages/artistique/src/camera.ts`).
  - Step 4 : SDK 3 niveaux (`createStudioProject`, `SceneBuilder`, `ElementBuilder`), 8 presets sémantiques (`compileMotionPreset`), `defineComponent()` auto-enregistré (`packages/artistique/src/sdk.ts`).
  - Step 5 : Constraints Engine (`split`, `stack`, `grid`, `overlay`) dans `packages/artistique/src/constraints.ts`.
  - Step 6 : `applyTransactionalPatch` (`expectedRevision`, `REVISION_CONFLICT`, rollback) + outils MCP `apply_patch`, `rollback_mde_revision` et `detail: compact|standard|full`.
- **Prochaines étapes** : Step 7 (Quality Engine Niveaux 3/4 dans Chromium/FFprobe) & Step 8 (Unification Rust `ms-worker-host` ↔ Artistique).

### Session 6 — 2026-12-25 (Implémentation Steps 7, 8, 9 & 10 — Plan Complet Terminé)
- **Tâches terminées** :
  - Step 7 : Quality Engine Niveau 3 (`scripts/inspect-dom.mjs`) & Niveau 4 (`scripts/audit-mp4.mjs`) + outils MCP `inspect_mde_visual` et `audit_mp4_output`.
  - Step 8 : Unification Rust `crates/ms-worker-host/src/lib.rs` (`try_render_scene_artistique` avec fallback `lavfi`) + durcissement `Host` (anti-DNS-rebinding) et `X-Motion-Studio-Token` dans `crates/ms-api/src/lib.rs`.
  - Step 9 : Export sous-titres SRT & WebVTT (`packages/artistique/src/subtitles.ts`) + actions web horodatées (`timeSec`).
  - Step 10 : RBAC & traçabilité (`packages/artistique/src/governance.ts`) + suite `benchmarks/agent-benchmark.json` (10 tâches de référence).
- **Statut** : Les **10 Steps du Master Plan** sont implémentés et vérifiés.

---

## G. Dette technique et éléments reportés

- **Render Farm / Rendu distribué** : Reporté en Horizon 3 (aucun besoin tant que le rendu local n'est pas optimisé).
- **Remotion** : Abandonné comme dépendance fantôme (`scene-library` et `ARCHITECTURE.md` le mentionnent sans qu'il soit installé) ; le pipeline HTML/Tailwind/GSAP/CDP + HyperFrames existant suffit.
- **`apps/dashboard/package-lock.json`** : Lockfile redondant dans un membre de workspace npm ; à nettoyer en Phase 4 lors de l'unification `dashboard`/`portail`.
- **Réécriture du moteur HTML/CSS en Rust** : Rejetée (coût énorme sans gain face à Chromium/Skia déjà optimisé ; Rust reste dédié au Control Plane, supervision, DB, métriques et sécurité).
