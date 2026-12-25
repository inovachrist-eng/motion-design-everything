# Plan d'Amélioration des Transitions — Motion Studio

> Objectif : Passer de transitions FFmpeg `xfade` génériques et coûteuses à un **système de transitions cinématiques à 3 niveaux**, rapide sur CPU modeste (2 cœurs / 8 Go RAM) et synchronisé à l'audio.

---

## 1. Diagnostic de l'existant

- **Ce qui existe** : 7 transitions FFmpeg `xfade` (`dissolve`, `fadeblack`, `smoothleft`, `smoothright`, `wipeleft`, `circleopen`, `zoomin`) + `acrossfade` dans `scripts/render-artistique.mjs`.
- **Limites identifiées** :
  1. **Coût CPU/RAM inutile** : `mergeBatchWithXfade` ré-encode l'intégralité de 6 scènes complètes (ex. 6 × 18s = 108s) alors que les transitions ne durent que `0,4s` chacune !
  2. **Rendu générique** : pas de motion blur directionnel, pas de `whip-pan`, pas de `zoom-punch`, pas de `luma-matte` / `film-burn`, pas de `split-curtain`.
  3. **Zéro transition intra-scène** : aucune transition entre 2 états visuels au sein d'une même scène (hors cross-fade de backgrounds `sequence` ajouté en Session 4).
  4. **Zéro Match-Cut** : un élément présent dans la scène N et N+1 ne peut pas se morpher fluidement.
  5. **Synchro audio basique** : SFX joué au début de la scène sans pré-riser (`-0,25s`) ni calage exact sur la frame de coupe.

---

## 2. Architecture Cible des Transitions (3 Niveaux)

### Niveau 1 — Transitions Intra-Scène & Caméra (DOM / Timeline)
- **Cross-fade de Backgrounds en temps réel** (`background.type = "sequence"`, déjà implémenté dans `backgrounds.ts`).
- **Masques & Volets CSS (`clip-path`)** : `iris-reveal`, `curtain-horizontal`, `diagonal-wipe` pilotés par `TimelineTrack` (0 surcoût FFmpeg).
- **Camera Transitions** : `whip-pan`, `dolly-zoom`, `focus-rack` sur le `CameraRig` (Step 3).
- **Match-Cut (`sharedElementId`)** : interpolation automatique de position/scale/opacité d'un élément partagé entre deux temps ou deux scènes.

### Niveau 2 — Transitions Inter-Scènes Cinématiques & Encodage Chirurgical (FFmpeg)
- **Optimisation majeure — Ré-encodage chirurgical (Segment-Only `xfade`)** :
  - Pour chaque coupe entre Scène A (`durA`) et Scène B (`durB`) avec transition `trDur` (ex. `0,5s`) :
    - Copier **sans ré-encodage** (`-c copy`) `[0 .. durA - trDur]` de A.
    - Ré-encoder **uniquement la fenêtre de `2 × trDur` (~1s)** autour de la coupe avec `xfade` + `acrossfade`.
    - Copier **sans ré-encodage** (`-c copy`) `[trDur .. durB]` de B.
  - **Gain attendu** : **4× à 6× plus rapide** sur 2 cœurs, RAM divisée par 3, zéro perte de qualité sur 95% de la vidéo.
- **Bibliothèque de presets cinématiques** :
  - `whip-pan-left` / `whip-pan-right` (slide rapide + flou directionnel `avgblur` pendant 0,3s).
  - `zoom-punch` (zoom-in dynamique + flash subtil).
  - `film-burn` / `luma-matte` (transition par masque de luminance).
  - `split-curtain` (ouverture centrale horizontale ou verticale).
  - `glitch-cut` (coupe tech rapide 0,25s pour scènes code/Oxide).

### Niveau 3 — Synchronisation Audio-Visuelle des Transitions
- **Pré-riser (`-0,25s` avant la coupe)** : montée sonore douce préparant le spectateur.
- **Impact / Whoosh exact (`0,00s` sur la frame de coupe)** : aligné sur l'offset exact de la transition.
- **Enveloppe de ducking** : la musique respire brièvement sur la transition puis redescend dès la reprise de la voix (`+0,35s`).

---

## 3. Feuille de Route d'Implémentation (4 Étapes)

| Étape | Contenu | Fichiers | Critère d'acceptation |
|---|---|---|---|
| **T1** | **Encodage chirurgical (Segment-Only `xfade`)** : ne ré-encoder que les fenêtres de transition. | `scripts/render-artistique.mjs` | Temps de fusion réduit ≥4× sur un documentaire 8 scènes ; zéro dérive A/V. |
| **T2** | **Presets cinématiques** : `whip-pan`, `zoom-punch`, `split-curtain`, `glitch-cut`, `luma-matte`. | `scripts/render-artistique.mjs`, `packages/shared-schemas/src/index.ts` | Tous les presets validés par Zod et testés en rendu `draft`. |
| **T3** | **Synchro SFX de transition** : pré-riser `-0,25s` + impact à `0,00s` + enveloppe audio propre. | `scripts/render-artistique.mjs` | Zéro collision entre SFX de transition et début de narration. |
| **T4** | **Transitions intra-scène & Match-Cut** : `clip-path` wipes + `sharedElementId` dans `scene-graph.ts`. | `packages/artistique/src/{scene-graph,timeline}.ts` | Transition fluide entre 2 états dans une même scène sans coupure. |
