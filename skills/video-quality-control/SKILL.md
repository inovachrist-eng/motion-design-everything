---
name: video-quality-control
description: Contrôle qualité des exports MP4, durée, résolution, cadrage et intégrité.
version: 0.1.0
---
# video-quality-control
1. Vérifier que `get_render_status` atteint `completed` sans erreur.
2. Lister l'artefact via `list_renders` et contrôler `size_bytes > 0` et `duration_ms`.
3. Valider le flux H.264 et la durée cible avant de passer au profil `production`.
