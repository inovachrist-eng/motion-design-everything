# Layouts, Icônes & Outils MCP

## Découverte avant création
- Appeler `discover_layouts` (familles : `editorial-2d`, `cinema-media`, `spatial-3d`, `code-terminal`, `data-viz`, `web-capture`).
- Appeler `discover_components` (`detail: compact|standard|full`) pour vérifier les propriétés et capacités supportées.
- Appeler `search_icons` pour utiliser les logos officiels `simple-icons` (sans boîte) ou les icônes UI `lucide`.

## Outils MCP essentiels
| Étape | Outil |
|---|---|
| Initialiser | `init_video_vision` (avec `style_pack` optionnel) ou `create_from_template` |
| Templates | `list_templates` (`motion://templates`) |
| Style Packs | `list_style_packs` (`motion://style-packs`) |
| Ajouter 1 scène simple (5 champs) | `add_scene_by_intent` |
| Auto-réparation déterministe | `autofix_mde` (doublons, fuites, couleurs, imports, cues, `autoDirector`) |
| Pipeline tout-en-un | `produce_video_pipeline` (`autofix` → `validate` → `contact-sheet.png` → render optionnel) |
| Écrire / fusionner un chapitre | `upsert_chapter` |
| Modifier une scène / un élément | `patch_mde_scene`, `patch_mde_element`, `apply_patch` |
| Boucle rapide 1 scène | `refine_mde_scene` (patch + validate + `--only-scenes` + contact sheet) |
| Ajuster une timeline | `update_mde_timeline` |
| Valider | `validate_mde`, `validate_mde_strict` |
| Planche-contact | `render_contact_sheet` → `build_contact_sheet` |
| Rendre | `render_mde_project` → `get_mde_render_status` |
| Auditer le MP4 | `audit_mp4_output(deep=true)` |
| Ressource d'index | `motion://llms.txt` |
