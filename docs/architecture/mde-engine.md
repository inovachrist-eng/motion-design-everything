# Architecture Centrale — MDE v5 (Moteur de Composition Audiovisuelle Agent-First)

> Documentation de référence centrale décrivant l'architecture réelle et vérifiée de MDE v5.

---

## 1. Architecture Globale de MDE

MDE v5 unifie la création déclarative par **templates High-Level** (layouts historiques compatibles v4/v5) et la **composition libre** par **Scene Graph + Timeline indépendante** :

```
Agent IA (MCP Gateway)
  ├── discover_components / get_component_spec  → @motion-studio/component-registry
  ├── validate_mde (Zod + QA niveaux A/B/C)     → @motion-studio/shared-schemas + qa.ts
  ├── patch_mde_scene / patch_mde_element       → patch.ts / scene-graph.ts
  ├── update_mde_timeline                       → timeline.ts
  └── preview_mde_scenes / render_mde_project   → scripts/render-artistique.mjs (Chrome CDP + FFmpeg)
```

---

## 2. Matrice d'Audit Honnête (4 statuts)

| Capacité | Statut réel | Preuve / Fichier |
|---|---|---|
| Schéma Zod MDE v4/v5 + normalisation | **Implémentée et testée** | `packages/shared-schemas/src/index.ts`, `schemas.test.ts` |
| Scene Graph libre (`composition.elements`, imbrication, patch élément) | **Implémentée et testée** | `packages/artistique/src/scene-graph.ts`, `engine-v5.test.ts` |
| Traduction layouts historiques → Scene Graph (`layoutToSceneGraph`) | **Implémentée et testée** | `packages/artistique/src/scene-graph.ts` |
| Timeline indépendante & évaluation déterministe (`evaluateTimelineAt`) | **Implémentée et testée** | `packages/artistique/src/timeline.ts`, `engine-v5.test.ts` |
| Component Registry intelligent + enregistrement dynamique | **Implémentée et testée** | `packages/component-registry/src/registry.ts`, `registry.test.ts` |
| Synchro audio (`audio.segments[].events[]` + `timingSource: measured/estimated`) | **Implémentée et testée** | `packages/artistique/src/timeline.ts`, `scripts/tts-local.mjs` |
| Validation A (Structurelle), B (Temporelle), C (Bornes visuelles statiques) | **Implémentée et testée** | `packages/artistique/src/qa.ts`, `engine-v5.test.ts` |
| Validation C avancée (inspection DOM Chromium temps réel / contraste) | **Absente** | Prévue en phase suivante (extension `preview-only` CDP). |
| Validation D (télémétrie rendu par scène / détection fuites mémoire) | **Implémentée partiellement** | Métriques globales dans `crates/ms-metrics`, pas encore par scène CDP. |
| Unification Rust `ms-worker-host` ↔ Artistique (fin `lavfi`) | **Déclarée mais non opérationnelle** | `crates/ms-worker-host/src/lib.rs` (Phase 4). |

---

## 3. Modèle Scene Graph (`packages/artistique/src/scene-graph.ts`)

- Chaque scène peut définir `composition: { width, height, background, elements: SceneNode[] }`.
- Types de nœuds supportés : `group`, `shape`, `text`, `image`, `video`, `code`, `chart`, `browser`, `badge`, `card`, `caption`.
- Chaque nœud possède : `id`, `type`, `visible`, `content`, `source`, `transform` (`x`, `y`, `width`, `height`, `scale`, `rotate`, `rotateX`, `rotateY`, `opacity`, `zIndex`), `style`, `props`, `children` (imbrication récursive).
- `patchSceneElement(spec, sceneId, elementId, patch)` modifie un seul élément sans reconstruire la scène.
- `layoutToSceneGraph(scene, dims)` convertit tout layout historique en `SceneComposition`.

---

## 4. Modèle Temporel (`packages/artistique/src/timeline.ts`)

- `TimelineSpec`: `{ duration, fps, tracks: TimelineTrack[], markers?: TimelineMarker[] }`.
- Propriétés animables : `opacity`, `x`, `y`, `scale`, `rotate`, `rotateX`, `rotateY`, `widthPct`.
- Easings : `linear`, `easeIn`, `easeOut`, `easeInOut`, `backOut`.
- `evaluateTimelineAt(timeline, timeSec)` est **100% déterministe** (aucune dépendance aux frames précédentes) et partage la même logique mathématique que le runtime navigateur `window.seekTo(t)`.
- Édition : `moveTrack(timeline, target, deltaSec)` et `upsertKeyframe(timeline, target, property, keyframe)`.

---

## 5. Component Registry (`packages/component-registry/src/registry.ts`)

- Expose `listComponents()`, `getComponent(id)`, `searchComponentsByIntent(query, capability?)`, `validateComponentConfig(id, config)` et `registerComponent(descriptor)`.
- Composants natifs enregistrés : `text`, `shape`, `code`, `chart`, `browser-tour`, `caption-bar`.
- Extensible sans modifier le cœur du moteur via `registerComponent()`.

---

## 6. Système Audiovisuel

- `scripts/tts-local.mjs` capture les événements `WordBoundary` / `SentenceBoundary` de `msedge-tts` et indique explicitement `timingSource: "measured" | "estimated"`.
- `scene.audio.segments[].events[]` (`animate-in`, `animate-out`, `highlight`, `set`) sont compilés en `TimelineTrack[]` via `compileAudioEventsToTracks()`.
- `scripts/render-artistique.mjs` applique `syncMode: "voice"`, alignement exact à la frame, `aresample=async=1:first_pts=0` et ducking musical `sidechaincompress`.

---

## 7. Système de Validation (`packages/artistique/src/qa.ts`)

- **Niveau A (Structurel)** : schéma Zod strict (`validateMdeSpec`), IDs uniques, références `web.*`/`assets.*`/`data.*`, existence des fichiers locaux.
- **Niveau B (Temporel)** : cibles de tracks présentes dans `composition.elements`, keyframes dans `[0, duration]`, segments audio `end > start`, risque de silence mort (`DEAD_SILENCE_RISK`).
- **Niveau C (Bornes visuelles)** : détection statique des éléments hors-cadre (`ELEMENT_OUT_OF_FRAME`) avec suggestion directe d'appel `patch_mde_element`.

---

## 8. Interfaces SDK & Outils MCP

- **SDK (`@motion-studio/artistique`)** : `compileSceneHtml`, `compileCompositionHtml`, `layoutToSceneGraph`, `evaluateTimelineAt`, `moveTrack`, `upsertKeyframe`, `compileAudioEventsToTracks`, `patchMdeScene`, `patchSceneElement`, `runStaticQa`, `resolveMdeProject`.
- **MCP (`apps/mcp-server`)** : `discover_components`, `get_component_spec`, `validate_mde`, `patch_mde_scene`, `patch_mde_element`, `update_mde_timeline`, `preview_mde_scenes`, `render_mde_project` (async), `get_mde_render_status`, `cancel_mde_render`, plus Resources `motion://registry/components` et `motion://capabilities/artistique`.

---

## 9. Règles de Compatibilité & Feuille de Route

- **Rétrocompatibilité garantie** : tous les fichiers MDE v4 (`tailwind-doc.mde.json`) et MDE v5 à layouts (`tailwind-doc-v2.mde.json`) restent 100% valides et rendables.
- **Prochaines étapes** :
  1. Unification `ms-worker-host` Rust ↔ Artistique (Phase 4).
  2. Inspection DOM temps réel dans Chromium (contraste, bounding boxes calculées) pour le Niveau C avancé.
  3. Benchmarks reproductibles sur 5 types de vidéos.
