# Rendu adaptatif, Planche-contact & QA

## Profils de rendu
- `draft` : 0.67×, 24fps, `ultrafast` (validation rapide).
- `preview` : 1.0×, 24fps, `veryfast` (contrôle visuel).
- `production` : 1.0×, 30fps, `fast`, CRF 17 (livraison finale).

## Boucle de QA obligatoire
1. `validate_mde_strict` → `ok: true` (0 erreur).
2. `render_contact_sheet` (`--preview-only`) → génère `scene-XX.png`.
3. `node scripts/contact-sheet.mjs --dir <preview-dir> --out <contact-sheet.png>` (ou outil MCP `build_contact_sheet`).
4. Inspecter visuellement `contact-sheet.png` (contrastes, marges, lisibilité, variété visuelle).
5. `render_mde_project(profile="production")`.
6. `audit_mp4_output` → vérifier résolution, FPS, codecs et dérive A/V.
