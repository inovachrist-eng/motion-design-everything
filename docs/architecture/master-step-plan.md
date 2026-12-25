# Analyse Complète de la Vision Motion Studio (#4) & Plan d'Implémentation en Steps

> Analyse approfondie du document architectural cible (9 couches, 20 sections) face à l'état réel vérifié du dépôt (Session 4), suivie d'un plan d'exécution pragmatique en **10 Steps**.

---

## 1. Analyse d'Écart — Vision #4 vs Projet Réel (9 Couches)

| # | Couche (Vision #4) | État réel vérifié | Écart principal à combler |
|---|---|---|---|
| **1** | **Agent Layer** | **Partiel** (`skills/` : 14 skills) | Ajouter le vocabulaire sémantique contrôlé (`cinematic-reveal`, `data-build`, etc.) et aligner les skills sur MDE v5. |
| **2** | **MCP Gateway** | **Implémenté (v1)** (`apps/mcp-server`, 26 outils, 3 Resources, 2 Prompts) | Ajouter `apply_patch` transactionnel (`expectedRevision`, rollback), 3 niveaux de verbosité (`compact`/`standard`/`full`), rôles/permissions. |
| **3** | **SDK Artistique** | **Partiel** (`packages/artistique` — fonctions bas/haut niveau) | Structurer explicitement en 3 niveaux (`studio.*` / `scene.*` / `element.*`) + `defineComponent()` auto-enregistré. |
| **4** | **Scene Graph** | **Implémenté (v1)** (`scene-graph.ts` — nœuds, `children`, `patchSceneElement`, `layoutToSceneGraph`) | Ajouter `Constraints Engine` (`split`, `stack`, `grid`), Nested Scenes et Data Binding dynamique. |
| **5** | **Timeline Engine** | **Implémenté (v1)** (`timeline.ts` — déterministe, `evaluateTimelineAt`, `moveTrack`, `upsertKeyframe`) | Basculer vers représentation native en **frames** (`durationFrames`, `startFrame`, `endFrame`) + 4 durées distinctes. |
| **6** | **Composition Engine** | **Partiel** (`backgrounds.ts` dynamique + 13 layouts + Scene Graph) | Ajouter `CameraRig` 2D/3D, transitions v2 (segment-only `xfade`, match-cut) et responsive (`16:9`, `9:16`, `1:1`). |
| **7** | **Rendering Engine** | **Fragile (Dual-Engine)** (Node CDP/Playwright + Rust `lavfi` déconnecté) | Unifier `crates/ms-worker-host` → Artistique, Windows Job Objects, et adaptateur WebGL/Three.js. |
| **8** | **Quality Engine** | **Implémenté (Niveaux A/B/C statique)** (`qa.ts`, `shared-schemas`) | Ajouter Niveau 3 réel (inspection DOM Chromium : bounding boxes, contraste) & Niveau 4 (audit MP4 final : frames noires, synchro A/V) + limites d'itérations. |
| **9** | **Export Engine** | **Implémenté (v1)** (`render-artistique.mjs` adaptatif, profils, ducking, LRU) | Ajouter encodage chirurgical transitions, sous-titres SRT/VTT/ASS, et verrouillage de reproductibilité (versions/polices/assets). |

---

## 2. Points Forts de la Vision #4 à Adopter & Pièges à Éviter

### À adopter absolument
1. **`apply_patch` différentiel avec `expectedRevision` & rollback** : indispensable pour éviter les réécritures massives de JSON et les conflits multi-agents.
2. **Timeline en frames (`startFrame`/`endFrame`/`durationFrames`)** : élimine les erreurs d'arrondi flottant entre Chromium et FFmpeg.
3. **3 niveaux de verbosité MCP (`compact`/`standard`/`full`)** : division par 3 à 5 des tokens consommés.
4. **Constraints Engine (`split`, `stack`, `grid`)** : l'IA exprime une intention spatiale au lieu de calculer des pixels.
5. **`defineComponent()` auto-enregistré** : transforme Motion Studio en vraie plateforme extensible.
6. **Limites d'itérations dans la boucle QA** : empêche un agent de boucler indéfiniment.

### Pièges à éviter
1. **Ne pas éclater trop tôt en 14 packages npm** (`@motion-studio/core`, `camera`, `layouts`, etc.) : garder 4–5 packages cohérents tant que les APIs évoluent vite.
2. **Ne pas construire de Render Farm ni 8 agents spécialisés** avant que la boucle 1 agent + QA visuelle Niveau 3/4 soit irréprochable.

---

## 3. Plan d'Implémentation Complet en 10 Steps

| Step | Nom | Objectif concret | Fichiers clés | Statut |
|---|---|---|---|---|
| **Step 1** | **Backgrounds Dynamiques Temps Réel** | 7 modes animés (`mesh-aurora`, `grid-pulse`, `particles`, `image-kenburns`, `video`, `animated-gradient`) + `sequence` changeant le BG en temps réel au milieu d'une scène. | `packages/artistique/src/backgrounds.ts`, `compiler.ts`, `scene-graph.ts`, `resolver.ts`, `shared-schemas` | **FAIT** |
| **Step 2** | **Transitions v2 & Encodage Chirurgical** | Ré-encodage segment-only autour des coupes (4–6× plus rapide), presets `whip-pan`/`zoom-punch`/`split-curtain`/`glitch-cut`/`luma-matte`. | `scripts/render-artistique.mjs`, `packages/shared-schemas/src/index.ts` | **FAIT** |
| **Step 3** | **Timeline Frame-Based & CameraRig 2D/3D** | `durationFrames`, `startFrame`, `endFrame`, 4 durées explicites, `CameraRig` (`dolly-in`, `kenburns`, `orbit`, `whip-pan`, keyframes). | `packages/artistique/src/{timeline,camera}.ts` | **FAIT** |
| **Step 4** | **SDK 3 Niveaux & `defineComponent()`** | High-Level (`createStudioProject`), Composition (`SceneBuilder`), Primitive (`ElementBuilder`), `defineComponent()` auto-enregistré, 8 presets sémantiques. | `packages/artistique/src/sdk.ts`, `packages/component-registry/` | **FAIT** |
| **Step 5** | **Constraints Engine, Responsive & Nested Scenes** | Layouts par contraintes (`split`, `stack`, `grid`, `overlay`), formats `16:9`/`9:16`/`1:1`. | `packages/artistique/src/constraints.ts`, `scene-graph.ts` | **FAIT** |
| **Step 6** | **MCP `apply_patch` Transactionnel & 3 Niveaux** | `apply_patch` (`expectedRevision`, historique, `rollback_mde_revision`, détection conflits) + `detail: "compact"|"standard"|"full"`. | `apps/mcp-server/src/index.ts`, `packages/artistique/src/patch.ts` | **FAIT** |
| **Step 7** | **Quality Engine Niveaux 3 & 4** | Inspection DOM réelle dans Chromium (`scripts/inspect-dom.mjs`) + audit MP4 final (`scripts/audit-mp4.mjs`) + outils MCP `inspect_mde_visual` / `audit_mp4_output`. | `scripts/{inspect-dom,audit-mp4}.mjs`, `apps/mcp-server/` | **FAIT** |
| **Step 8** | **Unification Rust ↔ Artistique & Sécurité OS** | Bridge Artistique dans `crates/ms-worker-host` (fin du stub `lavfi` seul), validation `Host` (anti-DNS-rebinding) + `X-Motion-Studio-Token` dans `ms-api`. | `crates/ms-worker-host/`, `crates/ms-api/` | **FAIT** |
| **Step 9** | **Web Capture v2 & Audio Engine / Sous-titres** | Actions web horodatées (`timeSec`) + export sous-titres `generateSrt` / `generateVtt` (`packages/artistique/src/subtitles.ts`). | `packages/artistique/src/subtitles.ts`, `shared-schemas` | **FAIT** |
| **Step 10** | **Multi-Agents, Permissions & Agent Benchmark** | Rôles RBAC (`viewer`/`editor`/`reviewer`/`renderer`/`admin`), `createAuditEntry`, et suite `benchmarks/agent-benchmark.json`. | `packages/artistique/src/governance.ts`, `benchmarks/` | **FAIT** |
