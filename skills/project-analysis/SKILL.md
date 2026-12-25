---
name: project-analysis
description: Analyse des projets React/Vite externes, extraction BrandKit et inventaire composants via MCP.
version: 0.1.0
---
# project-analysis
1. Appeler `scan_external_project(project_id, local_path)` pour extraire framework, tokens CSS et composants.
2. Utiliser `tree_fingerprint` pour éviter de ré-analyser un projet inchangé.
3. Consulter `list_projects` pour récupérer le `compact_summary` avant de lire des fichiers sources.
