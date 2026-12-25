---
name: motion-studio-workflow
description: Cycle de vie complet d'une production vidéo de bout en bout via MCP.
version: 0.1.0
---
# motion-studio-workflow
1. Vérifier/créer le workspace (`list_workspaces` / `create_workspace`) et le projet (`create_project`).
2. Si projet externe : `scan_external_project`.
3. Créer la vidéo (`create_video`), ajouter les scènes (`create_scene`), lancer `render_video(profile="draft")`.
4. Suivre `get_render_status` jusqu'à `completed` puis récupérer l'artefact via `list_renders`.
