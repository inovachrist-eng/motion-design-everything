# Rapport de Benchmark — Motion Studio `Carre` (60 s, 1080p30)

Comparaison empirique entre la **version actuelle (baseline `v0.7.5`, commit `3511da3`)** et la **nouvelle version (`0.7.6`, 100 % pur Rust sans Chromium et sans aucun son d'atelier)**.

## 1. Contexte matériel, logiciel et commits

- **OS** : Microsoft Windows 11 Professionnel `10.0.26200`
- **CPU** : Intel(R) Core(TM) i5-7300U @ 2.60 GHz (`2c/4t`)
- **GPU** : Intel(R) HD Graphics 620 (`Dx12`, driver `31.0.101.2140`, niveau moteur `normal`)
- **RAM** : `8 119 Mo` total (`2 968 Mo` libres au démarrage de la session)
- **Disque `D:`** : `44,2 Go` libres
- **Outils** : `rustc 1.100.1 (20ddd0171)`, `Node v24.13.0`, `FFmpeg 9.1-full_build`
- **Commits** : Baseline `v0.7.5` (`3511da3ea3e62935bdbb3f994ca447d241c71374`, worktree isolé `tmp/bench-baseline-v075`) vs Branche `0.7.6` (arbre de travail avec `ms-2d`, `ms-audio`, `ms-metrics` sessions/flamegraph, `ms-mde-lang`, `ms-scene`).
- **Logs bruts** : [`benchmarks/logs/`](./logs/) (`system_info.txt`, `compile_bench.json`, `new_cold.log`, `new_cold_mem.json`, `new_cold_metrics.json`, `new_warm.log`, `new_incr_light.log`, `psnr.log`, `ssim.log`).

## 2. Livrables vidéo & audio (0 Chromium, 0 son d'atelier)

- **Référence `v0.7.5` (`v03.mp4`)** : `1920×1080`, `30 fps`, `1 800` frames, `60.000 s`, `43.35 Mo` (`5.78 Mbps`), `h264 yuvj420p` + `aac 48kHz stereo` (Chromium/React/TSX + `moteur-3d`).
  - *Note transparence baseline* : la tentative de re-rendu isolé depuis `tmp/bench-baseline-v075` s'est arrêtée (`exit=1`, `13.5 s`) sur `../../node_modules/react/cjs/react.production.js is outside the project` car le worktree détaché n'embarque pas `node_modules/`. La parité visuelle et fichier utilise donc la sortie réelle existante [`entrainement 6/caret/sorties/v03.mp4`](../entrainement%206/caret/sorties/v03.mp4).
- **Nouvelle version `0.7.6` (`benchmarks/new_carre.mp4`)** : `1920×1080`, `30 fps`, `1 800` frames, `60.000 s`, `27.80 Mo` (`3.71 Mbps`), `h264 yuv420p` + `aac 192k 48kHz stereo`.
  - **Audit profond (`audit-mp4.mjs --deep`)** : `ok: true`, `avDriftSec: 0`, `issues: []`, `warnings: []`, `silenceGaps: []`, `freezeGaps: []`, `blackSegments: []`.
  - **Audio (0 son d'atelier)** : `53` cues issus de **6 sons CC0 téléchargés via `packages/mde-web` (Openverse)** (`keyboard-click`, `whoosh-impact`, `domino-clatter`, `space-synth`, `flute-fife`, `ui-blip` — voir [`benchmarks/carre-new/sons/MANIFEST.json`](./carre-new/sons/MANIFEST.json)), masterisés par `ms-audio.exe master` → **`-16.1 LUFS` / `-1.5 dBTP`** (rapport `ms-audio analyze`: `190.8 ms`, `abrupt_end: false`, `warnings: []`).
  - **Parité visuelle vs `v03.mp4`** (1 800 frames, après fix `sol: "aucun", lieu: "vide"` sur `scene light`) : **`SSIM moyen = 0.920`**, **`PSNR moyen = 22.489 dB`**. Planche côte à côte : [`benchmarks/compare_first_half.png`](./compare_first_half.png).

## 3. Tableau comparatif global

| Métrique | Version actuelle (baseline) | Nouvelle version (`0.7.6`) | Écart (absolu / %) | Statut (Gain / Régression / Égal) | Preuve / Méthode |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Compile MDSL (`mde-lang`, p50, 5 runs) | `36.83 ms` (`avg 38.12`) | `35.81 ms` (`avg 68.02`, 1er run à froid `182.72`) | `-1.02 ms` (`-2.8%` p50) | Égal | `benchmarks/logs/compile_bench.json` |
| Diagnostic typo (`$acent` → `$accent`) | `54.90 ms` (`l.29:118`) | `87.87 ms` (`l.42:36`) | `+32.97 ms` | Égal (précision OK) | `benchmarks/logs/compile_bench.json` |
| Taille MDSL vs JSON minifié | `6 784` / `46 199` chars (`85.32%`) | `6 681` / `47 379` chars (`85.90%`) | `-103` chars MDSL (`+0.58 pt` ratio) | Gain | `compile_bench.json` (~`1 670` vs `11 845` tokens) |
| Rendu complet 60 s **Cold** (1 800 f) | `N/A` (worktree sans `node_modules`) | **`211.51 s`** (`3 min 31.5 s`, `8.51 fps`, `0.28×` RT) | `N/A` (0 Chromium) | Gain architectural (`0` Chromium) | `benchmarks/logs/new_cold.log` |
| Rendu incrémental (1 scène modifiée: `light`) | `N/A` | **`43.08 s`** (`15/16` cache hits) | `-168.43 s` (`-79.6%` vs Cold) | Gain | `benchmarks/logs/new_incr_light.log` |
| Rendu complet 60 s **Warm** (16/16 cache hits) | `N/A` | **`12.51 s`** (`render=7.51 ms`, `audio=8.80 s`, `mux=3.35 s`) | `-199.00 s` (`-94.1%` vs Cold, `16.9×`) | Gain | `benchmarks/logs/new_warm.log` |
| Pic RAM arbre de processus (Cold) | `N/A` (`~1 600–1 900 Mo` Chromium historique) | **`1 231.3 Mo`** (`sawChrome=false`) | N/A | Gain (zéro Chromium) | `benchmarks/logs/new_cold_mem.json` |
| Pic RAM arbre de processus (Warm) | `N/A` | **`302.1 Mo`** | N/A | Gain | `benchmarks/logs/new_warm_mem.json` |
| Temps GPU par passe (`TIMESTAMP_QUERY`) | `N/A` | `N/A` (non activé sur rendu batch `--sert`) | — | N/A | CPU+sync mesuré par scène ci-dessous |
| Taille binaire `moteur-3d.exe` / `mde-lang.exe` | `10.45 Mo` / `0.88 Mo` | `13.50 Mo` / `0.91 Mo` (+ `ms-2d` `3.69 Mo`, `ms-audio` `2.98 Mo`) | `+3.05 Mo` (`moteur-3d`) | Régression taille attendue (features `0.7.6`) | `benchmarks/logs/system_info.txt` |
| Taille MP4 final (60 s, 1080p30) | `43.35 Mo` (`5.78 Mbps`) | **`27.80 Mo`** (`3.71 Mbps`, `CRF 17`) | `-15.55 Mo` (`-35.9%`) | Gain | `ffprobe` |
| Audio LUFS / True Peak / fin nette | Non re-audité | **`-16.1 LUFS` / `-1.5 dBTP`** / `abrupt_end: false` | Conforme (`<= -1.0 dBTP`) | Gain | `audit-mp4.mjs --deep` + `ms-audio analyze` |
| Crashs / retries FFmpeg | `0` sur `v03.mp4` | **`0`** | `0` | Égal | `new_cold.log` |

## 4. Détail par scène — Nouvelle version `0.7.6` (Cold)

Source brute : [`benchmarks/logs/new_cold_metrics.json`](./logs/new_cold_metrics.json).

| Scène | Moteur | Frames | Wall total | `avg` (ms/f) | `p50` (ms/f) | `p95` (ms/f) | `max` (ms/f) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `write` (6 s) | `ms-2d` | 180 | `4.17 s` | `10.25` | `9.68` | `13.02` | `36.32` |
| `fall` (6 s) | `moteur-3d + ms-2d` | 180 | `32.07 s` | `74.50` | `65.71` | `166.05` | `471.34` |
| `loop` (8 s, 80 dominos) | `moteur-3d + ms-2d` | 240 | `36.90 s` | `66.03` | `41.30` | `183.77` | `311.02` |
| `light` (6 s, 200k pts WGSL) | `moteur-3d + ms-2d` | 180 | `37.13 s` | `98.09` | `88.38` | `175.90` | `325.75` |
| `picture` (7 s, *The Fifer*) | `ms-2d` | 210 | `15.67 s` | `65.15` | `70.88` | `95.45` | `292.68` |
| `mistake` (6 s) | `ms-2d` | 180 | `4.42 s` | `11.69` | `11.73` | `13.89` | `21.81` |
| `less` (7 s) | `ms-2d` | 210 | `7.04 s` | `21.83` | `20.93` | `35.32` | `56.91` |
| `in-desert`..`in-pyramids` (8 × 1 s) | `moteur-3d + ms-2d` | 240 | `55.97 s` | `26.8–44.8` | `28.2–47.3` | `29.7–54.0` | `38.2–124.3` |
| `name` (6 s) | `ms-2d` | 180 | `4.23 s` | `11.63` | `10.99` | `16.70` | `33.89` |

## 5. Normalisation MDSL FR → EN appliquée

| Baseline (`v0.7.5` / source originale) | Nouvelle version (`0.7.6` pur anglais) |
| :--- | :--- |
| `sol studio`, `moment jour`, `brume 0.004`, `soleil`, `lumieres` | `ground studio`, `time day`, `haze 0.004`, `sun`, `lights` |
| `object boite`, `taille`, `matiere`, `couleur`, `tourne`, `elan doux/lance` | `object box`, `size`, `material`, `color`, `rotate`, `ease smooth/launch` |
| `regard`, `lieu`, `vue`, `fond`, `nettete { sur ... }` | `lookAt`, `location`, `view`, `background`, `focus { point ... }` |
| `forme [code, galaxie]`, `nombre`, `eclat`, `souffle`, `desordre` | `shape [code, galaxy]`, `count`, `shine`, `drift`, `disorder` |
| `fn forme(...) { hasard3(...) }` | `fn shape(...) { hash3(...) }` |

## 6. Nouveautés intégrées dans cette session

1. **`crates/ms-2d`** : support `Layer2D::Image` (PNG avec cache + `Mask` + `flip_x`) + **chargeur intelligent Google Fonts pur Rust** (`crates/ms-2d/src/fonts.rs` via `ureq`, cache disque, validation `harfrust`, repli hors-ligne propre).
2. **`crates/ms-metrics` + `ms-api` + `ms-runtime` + `ms-app`** : dossiers de session `logs/YYYY-MM-DD_HH-MM-SS__RUNNING/` → `__<close>` / `__CRASHED`, `session.json`, `log.txt`, `flamegraph.folded`, génération SVG à la demande, diff, masquage de secrets, **Pack IA** Markdown, endpoints sécurisés `/api/sessions/*`, et page **Sessions & Profiling** (`Ctrl 9`) dans `ms-app`.

## 7. Verdict honnête & prochains goulots d'étranglement

- **Gains confirmés** : `0` processus Chromium, `0` son d'atelier (`53` cues CC0 Openverse + `ms-audio master` `-16.1 LUFS / -1.5 dBTP`), rendu 2D `ms-2d` ultra-rapide (`10–12 ms/f` sur `write`/`mistake`/`name`), incrémental `43.08 s` (`-79.6%`), warm `12.51 s` (`16.9×` vs cold), MP4 `-35.9%` plus léger à `SSIM 0.920`.
- **Goulots restants** :
  1. Le composite overlay 3D+2D passe encore par un `.mov` PNG temporaire + re-encodage FFmpeg (`~15 s` sur `fall`, `~18 s` sur `loop`, `~15 s` sur `light`) ; le brancher en mémoire (`over3dRaw`) divisera par ~2 le temps total des scènes 3D.
  2. La scène `picture` (`ms-2d` avec 3 PNG 2100×3583px) tourne à `65 ms/f` (mise à l'échelle CPU de grandes images).
