# Plan de Performance & Optimisation — Motion Studio

## 1. Discipline : Mesurer Avant d'Optimiser
Toute optimisation suit le cycle : **Baseline mesurée → Modification → Nouvelle mesure → Rapport de diff**. Aucune optimisation risquée n'est appliquée sans test et possibilité de rollback.

## 2. Profils de Rendu Vidéo

| Profil | Résolution / Scale | FPS | Codec / CRF | Usage |
|---|---|---|---|---|
| `draft` | 0.5x (ex. 960×540) | 24 / 30 | H.264 rapide (`ultrafast`, CRF 28) | Itération agent IA & validation rapide |
| `preview` | 0.75x (ex. 1280×720) | 30 | H.264 (`veryfast`, CRF 23) | Revue visuelle humaine |
| `production` | 1.0x (1920×1080) | 30 / 60 | H.264 (`medium`, CRF 18) | Livraison standard |
| `high_quality` | 1.0x / 4K | 60 | H.264 / ProRes (`slow`, CRF 14) | Master final |

## 3. Optimisations de Rendu Vérifiées
- **Cache par scène (hash)** : `sha256(scene_config + assets_hashes + brandkit_hash + profile)`. Les scènes inchangées ne sont pas re-rendues ; Rust pilote FFmpeg pour concaténer sans ré-encodage (`-c copy`) quand les paramètres de flux correspondent.
- **Concurrence adaptative** : `ms-worker-host` calcule `concurrency` Remotion selon la RAM libre et les cœurs CPU mesurés par `ms-metrics`.
- **Cache d'assets & polices** : pré-indexation par SHA-256 côté Rust pour éviter les rechargements multiples dans Chromium.
- **Reprise & Annulation** : découpage en segments `frameRange` pour les vidéos longues + arrêt instantané via Windows Job Objects.

### Mesurer la mémoire
`node --experimental-strip-types scripts/bench-mde.mjs --films sdk,<film.json>` donne, pour de vrais films, le pic de mémoire, qui la tient (navigateur, FFmpeg, moteur) et le temps par seconde de film. `--chrome <chemin>` compare deux navigateurs.

## 4. Optimisation des Tokens IA
- Résumés compacts pré-calculés (< 300 tokens par projet/vidéo).
- Fingerprints SHA-256 pour n'analyser que les fichiers modifiés.
- Pagination stricte sur tous les endpoints et outils MCP.
- Chargement des Skills à la demande via `.agents/skills/registry.json`.

## Utiliser tout le matériel (27 décembre 2026)

Film `precis-03`, 20 s en 1080p, sans cache, sur un i5-7300U (2 cœurs, 4 fils), HD 620, 8 Go, disque dur. Une mesure de chaque.

| | Avant | Après |
| --- | --- | --- |
| Durée | 125,6 s | **67,8 s** |
| Processeur | 56 % | 66 % |
| Carte graphique (dessin) | 10 % | 22 % |
| Mémoire libre au plus bas | 2 789 Mo | 2 411 Mo |
| Taille du film | 28,0 Mo | 36,6 Mo |

- **Deux scènes à la fois** sur un petit PC quand 2,5 Go sont libres au départ, sinon une seule.
- **Compression par la puce Intel** (`h264_qsv`), deux crans plus fine que `libx264`. Face aux images d'origine, l'écart de SSIM est de 0,0005 en moyenne sur quatre images. NVENC et AMF restent réservés aux brouillons : leur qualité n'a pas été comparée.
- Pour revenir à l'ancienne façon : `--concurrency 1 --encoder x264`.
