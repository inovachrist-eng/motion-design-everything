---
name: mde-quality-control
description: Mandatory pre-render and post-render QA workflow for MDE v5 — validate_mde_strict, TEXT_DENSITY_HIGH, contact-sheet.png, and audit_mp4_output.
version: 1.0.0
---

# MDE Quality Control

1. **Validation statique bloquante** : exécuter `validate_mde_strict` (0 erreur ; examiner tout warning `TEXT_DENSITY_HIGH` ou `VISUAL_MONOTONY`).
2. **Planche-contact avant 1080p** :
   - Appeler `render_contact_sheet` (`--preview-only`).
   - Assembler via `build_contact_sheet` (`scripts/contact-sheet.mjs`) en une grille `contact-sheet.png`.
   - Inspecter visuellement la grille (contraste, alignement, texte coupé, variété).
3. **Correction chirurgicale** : corriger uniquement les scènes concernées via `patch_mde_scene` et re-vérifier avec `--only-scenes`.
4. **Audit MP4 final** : exécuter `audit_mp4_output` (`scripts/audit-mp4.mjs`) pour contrôler résolution, FPS, codecs et dérive audio/vidéo.
