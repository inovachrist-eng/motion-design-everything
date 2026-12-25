# Plan d'Implémentation Optimisé — Motion Studio

> Ce plan respecte les 7 principes d'évolution : ne pas tout réécrire, traiter les dépendances dans le bon ordre, prioriser les fondations, livrer progressivement, mesurer avant/après, préserver la compatibilité et limiter la complexité.

---

## Vue d'ensemble des Phases

```
Phase 1 (P0) : Performance PC + Sécurité SSRF + Portabilité
   ↓
Phase 2 (P0/P1) : Schémas MDE v5 + Patch Partiel + Upgrade Visuel + Tailwind Documentary v2
   ↓
Phase 3 (P1) : Rationalisation MCP Gateway (Async) + Quality Engine Automatisé
   ↓
Phase 4 (P2) : Unification Rust Control Plane ↔ Artistique Renderer + Registre Composants
   ↓
Phase 5 (P3) : Scene Graph Complet + Audio Storytelling + Multi-Agents & Benchmarks
```

---

## Phase 1 — Performance, Sécurité & Stabilité Immédiate (P0)

**Objectif** : Rendre le build vidéo fluide sur le poste cible (2 cœurs / 7,9 Go RAM), éliminer les failles SSRF et les chemins hardcodés.

| ID | Tâche | Fichiers | Critères d'acceptation | Tests requis |
|---|---|---|---|---|
| `P1-01` | **Concurrence adaptative & plafond CPU/RAM** : calculer `concurrency` via `os.availableParallelism()` et `os.freemem()` (1 worker par défaut sur ≤2 cœurs ou ≤8 Go RAM), ajouter `-threads 2` sur tous les appels FFmpeg, lancer Chrome/FFmpeg en priorité basse (`BELOW_NORMAL`). | `scripts/render-artistique.mjs` | PC reste fluide pendant le build ; plus de saturation RAM/swap. | Test unitaire de calcul de concurrence + benchmark build 3 scènes. |
| `P1-02` | **Éliminer `<feTurbulence>` SVG par frame** : remplacer le filtre SVG temps réel par une texture grain pré-calculée (PNG/CSS léger) ou un filtre FFmpeg optionnel ; alléger les `blur-3xl` coûteux. | `packages/artistique/src/compiler.ts`, `scripts/render-artistique.mjs` | Zéro `<feTurbulence>` dans le DOM animé ; temps/frame réduit ≥40%. | Test HTML généré (`artistique.test.ts`) + mesure ms/frame avant/après. |
| `P1-03` | **Profils `draft` / `preview` / `production` & purge cache LRU** : supporter `--profile` (ex. `draft`: 1280×720 @ 24fps, `ultrafast`, `crf 26`) et limiter la taille de `.artistique-cache` (nettoyage LRU + profils Chrome temporaires). | `scripts/render-artistique.mjs` | Build `draft` ≥2,5x plus rapide ; cache borné (ex. ≤500 Mo). | Test CLI `--profile draft` + test éviction cache. |
| `P1-04` | **Protection SSRF & suppression chemins hardcodés** : bloquer IP privées (`127.0.0.0/8`, `10.0.0.0/8`, `169.254.169.254`, `::1`, `file://`), valider les redirections ; résoudre les chemins via `import.meta.url` au lieu de `D:/CODAGE/...`. | `scripts/capture-web.mjs`, `packages/artistique/src/resolver.ts`, `apps/mcp-server/src/index.ts`, `scripts/render-chromium-mp4.mjs` | Toute URL interne/privée est rejetée avec erreur claire ; zéro chemin `D:/CODAGE` restant. | Tests unitaires SSRF (URLs autorisées vs bloquées). |
| `P1-05` | **Dépendances explicites & validation tests Rust** : déclarer `tailwindcss` et `gsap` dans `packages/artistique/package.json` ; valider `cargo test --workspace -j 2`. | `packages/artistique/package.json` | Suites Vitest et Cargo 100% vertes. | `vitest run` + `cargo test --workspace -j 2`. |

---

## Phase 2 — Schéma MDE v5, Patch Partiel & `tailwind-documentary` v2 (P0/P1)

**Objectif** : Fiabiliser le contrat de données pour les IA et prouver le saut qualitatif sur `tailwind-documentary` v2.

| ID | Tâche | Dépendances | Fichiers | Critères d'acceptation |
|---|---|---|---|---|
| `P2-01` | **Schéma Zod MDE v4/v5** : implémenter la validation stricte dans `packages/shared-schemas` avec erreurs actionnables (champ, règle, suggestion de correction) et migration transparente v4→v5. | Phase 1 | `packages/shared-schemas/src/*` | `tailwind-doc.mde.json` valide en v4 ; erreurs invalides claires pour un LLM. |
| `P2-02` | **Patch partiel de scène** : utilitaire `patchMdeScene(spec, sceneId, patch)` + `--only-scenes <ids>` / `--preview-only` pour ne re-rendre qu'une scène modifiée. | `P2-01` | `packages/artistique/src/*`, `scripts/render-artistique.mjs` | Modifier 1 scène sur 24 = 23 cache hits, 1 seul rendu. |
| `P2-03` | **Upgrade visuel Artistique** : polices éditoriales locales (zéro `Segoe UI`), `text-wrap: balance` (anti-orphelins), coloration syntaxique des blocs code/diff, sous-titres synchronisés, waypoints de scroll web + callouts, échelles de graphiques lisibles, rythmes visuels variés. | `P1-02`, `P2-01` | `packages/artistique/src/compiler.ts`, `packages/artistique/src/types.ts` | Previews sans orphelins, code coloré, sous-titres lisibles, capture web cadrée. |
| `P2-03bis` | **Moteur de Synchronisation Audio / Voix / Scènes** : capturer les timestamps `WordBoundary`/`SentenceBoundary` dans `tts-local.mjs` (cache `.timing.json`), piloter la durée de scène sur la voix réelle (+0,5s respiration au lieu de `minDuration` surdimensionné), synchroniser les révélations visuelles & sous-titres sur ces timestamps, éliminer la dérive AAC (`aresample=async=1:first_pts=0`, offsets alignés à la frame), supprimer la collision SFX/GSAP-exit/`xfade` et ajouter le ducking musical (`sidechaincompress`). | `P1-01`, `P2-03` | `scripts/tts-local.mjs`, `scripts/render-artistique.mjs`, `packages/artistique/src/compiler.ts` | Zéro silence mort involontaire, zéro dérive A/V sur 10+ min, éléments révélés au rythme de la voix, ducking propre. |
| `P2-04` | **Production `tailwind-documentary` v2** : réécrire/enrichir le storyboard et produire v2 avec le moteur optimisé et la synchro audio-visuelle. | `P2-03bis` | `productions/tailwind-documentary/*` | Rendu complet sans ralentissement critique du PC ; synchro voix/scènes et previews validées. |

---

## Phase 3 — Rationalisation MCP Gateway & Quality Engine (P1)

**Objectif** : Rendre l'interface MCP fluide, non-bloquante et auto-vérifiée pour les agents IA.

| ID | Tâche | Dépendances | Fichiers | Critères d'acceptation |
|---|---|---|---|---|
| `P3-01` | **Déduplication & rendu asynchrone MCP** : fusionner `render_artistique_video` et `render_mde_project` en un outil cohérent retournant un `job_id` immédiatement, avec suivi/annulation. | Phase 1 | `apps/mcp-server/src/index.ts` | Zéro timeout bloquant de 15 min ; annulation propre. |
| `P3-02` | **Outils MCP de validation, patch & découverte** : ajouter `validate_mde`, `patch_scene`, `preview_scene`, `list_layouts` ; exposer les schémas MDE et palettes en MCP Resources + Prompts guidés. | `P2-01`, `P2-02` | `apps/mcp-server/src/index.ts` | Un agent peut valider, prévisualiser et corriger 1 scène en ≤3 appels MCP. |
| `P3-03` | **Quality Engine automatisé** : vérifications pré-rendu (médias existants, durées, ratios) et inspection DOM dans Chromium (détection overflow, texte tronqué, éléments hors cadre). | `P2-03` | `packages/artistique/src/qa.ts` | Rapport JSON compact listant les défauts avant l'export MP4 final. |

---

## Phase 4 — Unification Rust Control Plane & Composants Intelligents (P2)

**Objectif** : Supprimer le Dual-Engine Split et aligner l'architecture sur `docs/ARCHITECTURE.md`.

| ID | Tâche | Dépendances | Fichiers | Critères d'acceptation |
|---|---|---|---|---|
| `P4-01` | **Adaptateur Artistique dans `ms-worker-host`** : remplacer `render_scene_ffmpeg` (`lavfi`) par l'invocation supervisée du moteur Artistique avec remontée de progression. | Phase 1, 3 | `crates/ms-worker-host/src/lib.rs` | Un rendu lancé via l'API Rust produit une vraie vidéo Artistique. |
| `P4-02` | **Durcissement OS/API Rust** : Windows Job Objects (zéro processus orphelin), validation `Host` + token de session local dans `ms-api`. | `P4-01` | `crates/ms-worker-host/`, `crates/ms-api/src/lib.rs` | Fermeture du runtime tue proprement tous les enfants Chrome/FFmpeg. |
| `P4-03` | **Registre de Composants Intelligents & UI unique** : enrichir `packages/component-registry` (4 familles, découverte par intention) ; unifier `apps/dashboard` et `portail` (supprimer la duplication et `apps/dashboard/package-lock.json`). | `P2-01` | `packages/component-registry/`, `apps/dashboard/`, `portail/` | 1 seule UI maintenue ; recherche de composants par intention opérationnelle. |

---

## Phase 5 — Horizon 2/3 : Scene Graph Complet, Audio Avancé & Multi-Agents (P3)

- `P5-01` : Scene Graph hiérarchique complet (parent/enfant, contraintes, caméras) & Timeline multi-pistes frame-based.
- `P5-02` : Audio storytelling (ducking dynamique, alignement mot-à-mot, événements visuels sur marqueurs audio).
- `P5-03` : Suite **Agent Benchmark** (8 tâches de référence mesurant tokens, appels MCP, temps de rendu, taux de réussite) et orchestration multi-agents optionnelle.

---

## Stratégie de Migration & Risques

- **Compatibilité MDE v4 → v5** : Un adaptateur `normalizeMdeSpec()` convertit automatiquement tout fichier `$schema: "mde/v4"` en représentation interne v5 sans casser `tailwind-doc.mde.json`.
- **Risque 1 (Régression visuelle)** : Mitigé par des tests de snapshot/preview sur `tailwind-documentary` avant/après chaque phase.
- **Risque 2 (Contention ressources)** : Mitigé dès `P1-01` par le plafond dynamique CPU/RAM et les profils `draft`.
- **Risque 3 (Sur-ingénierie)** : Chaque phase livre un gain mesurable et vérifiable avant d'entamer la suivante.
