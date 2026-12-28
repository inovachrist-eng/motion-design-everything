---
name: logiciel-motion-studio
description: Travailler sur le code du logiciel Motion Studio (portail, MCP, crates Rust, paquets) : analyser un projet externe, réutiliser un composant, mesurer une optimisation, garder la documentation juste, lire moins. Jamais pour faire un film (skill `mde`).
version: 1.0.0
---
# Travailler sur Motion Studio

**Lire moins.** `limit` sur tous les outils `list_*`. S'appuyer sur `compact_summary` et les identifiants avant d'ouvrir une source. Un seul skill à la fois (`list_skills`, puis `get_skill`).

**Analyser un projet externe.** `scan_external_project(project_id, local_path)` : cadre, couleurs CSS, composants. `tree_fingerprint` inchangé : ne pas recommencer. `list_projects` donne le résumé.

**Réutiliser avant de créer.** `search_components` d'abord. Ressemblance de 80 % ou plus : composant commun (`abstract`) ; 55 à 79 % : adaptateur (`adapter`) ; moins : garder séparés (`keep_separate`). `createBrandAdapter` garde l'identité de chaque projet.

**Optimiser avec une preuve.** Mesurer avant (`get_system_metrics`, `list_renders`, `node scripts/bench-3d.mjs` pour la 3D), changer une chose, mesurer après. Le cache SHA-256 évite de refaire les scènes inchangées. Rien de risqué sans test ni retour en arrière.

**Garder la documentation juste.** Un contrat API, un schéma SQLite, un outil MCP ou un skill change : `docs/doc-map.json` dit quelle page suit, dans le même commit. Vérifier avec `node scripts/check-docs-drift.mjs --self-test`.

**Ne jamais toucher aux données de la personne.** Tout programme d'essai se lance avec `--data-dir` vers un dossier à part, même pour lire son aide : sans lui, il ouvre la vraie base et la migre.

**Reprendre sans perdre.** Une mission longue tient son état dans un fichier de `docs/architecture/` : fait et vérifié, prochaine action, décisions. Non testé s'écrit « non testé ».
