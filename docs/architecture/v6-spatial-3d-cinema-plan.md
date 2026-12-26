# Plan d'Implémentation — MDE v7.1 « True 3D Spatial World » & Pilote `entrainement/3/v6` (30 s)

Ce document pérennise le plan d'architecture et d'implémentation **MDE v7.1** visant à remplacer les diapositives 2D statiques et les animations rigides par un **véritable moteur spatial 3D WebGL1 + projection perspective 4×4 unifiée + caméra spline 6-DOF + audio-réactivité mot-à-mot**.

## Architecture du Pipeline v7.1

```text
Audio maître + Words[] (horodatage exact)
  → Purge & Résolveur d'assets propres (scripts/resolve-clean-media.mjs)
  → Storyboard v7.1 (strictMotionRules)
  → Validateur Statique Gate 0 (0 hold > 3s, 0 linear, 0 SVG stiff, 0 clip pollué)
  → Moteur Spatial 3D (packages/artistique/src/spatial-world-3d.ts)
      ├── WebGL1 3D Volumétrique (monuments, fléau, ruban G7, spectre 3D, ondes, fog OKLab, 420 bokeh)
      └── HUD Vectoriel Projeté 4×4 (plaques photo DOF, typo cinétique, lignes de repère)
  → Rendu 1080p 24fps + Inspection multi-instants + Audit MP4 --deep
```

## Chantiers clés
1. **Hygiène typographique universelle** : `packages/artistique/src/typography.ts` (`escHtml`, `formatFrenchTypography`).
2. **Éradication du scintillement** : `compiler.ts` (verrou CSS `transition: none !important`, suppression plafond 44 %, fix flash `tl.fromTo`, suppression double `scale` sur DOM texte), `physics.ts`, `vector-story.ts`, `diagrams.ts`, `render-artistique.mjs` (`V_BATCH_SIZE = 16`, attente `window.__mdeRiveReady`).
3. **Runtime WASM Rive réel** : `packages/artistique/src/rive-actor.ts` (chargement asynchrone `/rive/canvas_advanced.mjs`, `sm.advance(dt)` + `artboard.advance(dt)`, `renderer.align(...)`).
4. **Moteur spatial 3D continu** : `packages/artistique/src/spatial-world-3d.ts` (enregistré dans `layout-registry.ts`, `component-manifest.ts`, `index.ts`).
5. **Gouvernance bloquante** : `strictMotionRules` dans `types.ts` et `validator-v7.ts`, refonte des 3 skills MDE.
6. **Purge des anciens assets & pilote `entrainement/3/v6` (30 s)** : suppression de `assets/clips`, `assets/clips-v2`, `clips.json`, `clips-full.json` ; téléchargement d'assets Wikimedia haute résolution dans `entrainement/3/v6/assets/` ; rendu et audit de `dette-japonaise-v6-pilot-30s.mp4`.

## Feuille de route vers l'Intégrale `v6` (12 min 51 s)
1. Valider visuellement le pilote **30 s** (`00:00 → 00:30`).
2. Étendre le résolveur d'assets propres et la transcription mot-à-mot sur `full-reference.wav` (`771,74 s`).
3. Construire 5 chapitres `spatial-world` distincts (1 monde 3D par acte + transitions motivées) respectant `strictMotionRules`.
4. Rendre et auditer chaque chapitre indépendamment puis assembler le master 1080p 24 fps final.
