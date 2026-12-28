# Observabilité & Monitoring — Motion Studio

## 1. Budget Ressources du Monitoring
Le collecteur Rust (`crates/ms-metrics`) doit consommer **< 1,5 % CPU** et **< 25 Mo RAM** au repos.

## 2. Métriques Collectées
- **Système Windows** (`sysinfo` + Win32 PDH via `windows-rs`) :
  - RAM totale/disponible, RAM de `MotionStudio.exe` et de chaque Worker/Chromium.
  - CPU global et par processus, threads, I/O disque, espace disque, débit/erreurs réseau, connexions actives.
  - GPU / VRAM / Température : `nvml-wrapper` (NVIDIA, chargement dynamique optionnel) + PDH `GPU Engine` / DXGI en repli gracieux.
- **Applicatives** : temps de démarrage, latence API par endpoint, durée des appels MCP, temps SQLite, taille DB, file d'attente jobs, durée de rendu, FPS effectif, cache hit/miss, taux de réussite, taille des MP4.
- **IA (honnêtes)** : appels MCP, octets retournés, retries, corrections, durée ; tokens d'entrée/sortie et coût **uniquement lorsque fournis par l'API du modèle**.

## 3. Rétention, Rotation & Corrélation
- Chaque mesure est corrélée à `(workspace_id, project_id, video_id, version_id, render_id, job_id, session_id)`.
- Ring buffer 1s en mémoire (15 min) → SQLite brut (24h) → agrégé 1 min (7j) → agrégé 1h (90j).
- Logs structurés JSONL (`tracing-appender`) avec rotation quotidienne et plafond disque (50 Mo).

## 4. Analyse Comparative & Assistant d'Optimisation
- Comparaison automatique `V(n-1)` vs `V(n)` et avant/après optimisation (RAM pic, durée rendu, taille fichier, appels MCP).
- Génération de recommandations structurées : **problème**, **mesures justificatives**, **gravité**, **cause probable**, **solution proposée**, **gain estimé**, **risque de régression**, **résultat après application**.

## 5. Direct
Chaque appel d'outil de l'IA devient une ligne de `ai_activity`, envoyée au portail avec la scène en cours. Rien ne sort de l'ordinateur.

## 6. Atelier
Chaque élément garde son `journal.jsonl` : création, versions, usages par projet, bons et mauvais résultats, archivage. Au démarrage, une ligne `start:` par étape (dossiers, base, films, atelier) donne les millisecondes écoulées : un départ lent dit lui-même où il a attendu. Un atelier de départ illisible est signalé dans le journal du programme, sans l'empêcher de démarrer.
