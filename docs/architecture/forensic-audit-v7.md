# Audit Architectural Forensique & Évolution MDE v7 (`7.0.0`)

## 1. Synthèse de l'audit sur code réel
- **Anomalies forensiques prouvées sur `entrainement/3/v4.1/storyboard.mde.json` (44 scènes, 779,3 s)** :
  1. **Schema Drift (9 clés racines + drift interne)** : `content` (18), `archetypeData` (11), `dialogue` (6), `chart` (2), `data` (1 : `v4-11`), `quote` (1), `stats` (1), `timelineRail` (1), `flowDiagram` (1). Drift interne sur les 12 scènes `video-overlay-card` (`mode`/`callout` vs `frameMode`/`callouts`).
  2. **Cues aveugles & cibles fantômes** : 23/44 scènes ciblant `subtitle` absent, 6/6 `character-stage` ciblant `title`/`subtitle` avec `trigger`/`attitude`, `v4-40` ciblant `bars[0]` sur un `line` chart, 8 scènes avec `reveal` dupliqué.
  3. **Conflit audio & bugs de dérive A/V découverts** : réplique vide `"text": ""` sur `v4-26`, 39/44 scènes à pas arithmétiques constants, bug `+5.04s` de padding `xfade` appliqué même sur les transitions `cut`, et bug `+12.6s` sur le curseur RMS lip-sync (`rmsCursor += totalFrames`).
  4. **Double identifiant `key`/`id` & poisoning du cache** : `tl.to('#art-progress', ...)` injecté même avec `hideFooter: true`, invalidant 100 % du cache MP4 à chaque insertion de scène.
  5. **Scènes statiques trop longues** : `v4-44` (`kinetic-text`) = 33,6 s, `v4-08`/`v4-32` = 29,6 s.
  6. **Mémoire sur projets longs (30–60 min)** : `spawnSync` RMS plafonné à `64 Mo` (`ENOBUFS` sur 60 min).

## 2. Architecture MDE v7 implémentée
- **Schémas JSON stricts** : `schemas/tokens-v7.schema.json`, `schemas/vision-v7.schema.json`, `schemas/storyboard-v7.schema.json`.
- **Diagnostics structurés IA** : `packages/artistique/src/diagnostics.ts` (`MdeDiagnostic`).
- **Manifestes de capacités Backends** : `packages/artistique/src/backends.ts` (`BACKEND_CAPABILITIES`, `checkBackendCapability`).
- **Contrats déclaratifs sans JS arbitraire** : `packages/artistique/src/contract-engine.ts` (`ContractExpr`, `evaluateContracts`).
- **Registre unifié de composants & `targetableSlots`** : `packages/artistique/src/component-manifest.ts` (`queryMdeCapabilities`, `detectRedundantComponent`).
- **Migration automatique `v2..v6 → v7`** : `packages/artistique/src/migrator.ts` & `scripts/mde-migrate.mjs`.
- **Validateur statique multiniveau (6 niveaux, zéro effet de bord)** : `packages/artistique/src/validator-v7.ts`.
- **Compilateur `MDE IR` frame-exact & validation différentielle** : `packages/artistique/src/ir.ts`.
- **Planificateur segmenté & journal `--resume`** : `packages/artistique/src/planner.ts`.
- **Rendu & streaming** : `scripts/render-artistique.mjs` (gate statique avant Playwright, extraction PCM RMS en streaming, `overlapOutFrames = 0` sur `cut`, `rmsCursor += nominalFrames`, `document.fonts.ready`, `window.__mdeDisposeScene()`).
- **Attitude réelle des personnages & filtrage duo** : `character-editorial-svg.ts` & `vector-story.ts` (sourcils `.char-brow-l`/`.char-brow-r`, `cueMatchesSpeaker`).
- **Inspection visuelle ciblée** : `scripts/inspect-dom.mjs` (collisions `SLOT_BOUNDING_BOX_OVERLAP` entre slots `[data-cue-target]`).
- **Noyau Rust `ms-mde-core`** : support récursif de `chapters[].sequences[].scenes[]` dans `crates/ms-mde-core/src/validator.rs`.
