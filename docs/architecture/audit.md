# Audit Technique & Performance — Motion Studio

> Date : 2026-12-25 | Commit : `78d8cbe` (`main`) | Mode : Lecture seule (Phase 1)

---

## 1. Organisation réelle du projet : le « Dual-Engine Split »

L'exploration intégrale du dépôt révèle une réalité architecturale critique : **le projet contient deux moteurs indépendants qui ne communiquent pas entre eux**.

### Plan A — Control Plane Rust & UI (`crates/*`, `apps/dashboard`, `portail`)
- **Crates Rust fonctionnelles** :
  - `crates/ms-core` : modèles métier (`Workspace`, `Project`, `Video`, `Scene`, `RenderJob`, `RenderProfile`), `PathGuard` (`security.rs`), erreurs (`CoreError`).
  - `crates/ms-db` : SQLite via `sqlx` avec 4 migrations (`0001_init.sql` à `0004_observability.sql`).
  - `crates/ms-api` : serveur Axum sur `127.0.0.1:4789` (REST + WebSocket + garde `Origin` + métriques par requête).
  - `crates/ms-metrics` : collecte live CPU/RAM/latence (`sysinfo`), ring buffer 300 points, comparateur de rendus et générateur de recommandations.
  - `crates/ms-analyzer` : scanner de projets externes React/Vite (extraction de tokens CSS, détection de composants, calcul de similarité).
  - `crates/ms-worker-host` : superviseur de jobs (`RenderManager`) et bridge TTS (`tts.rs`).
  - `crates/ms-runtime` : binaire Windows avec icône tray (`tray.rs`), servant `portail/dist` ou `apps/dashboard/dist`.
- **Faille majeure du Plan A** : dans `crates/ms-worker-host/src/lib.rs` (`render_scene_ffmpeg`, lignes 222–260), le rendu vidéo ne lance ni Remotion, ni Node, ni Artistique : il génère de simples **rectangles de couleur unie via FFmpeg `lavfi`** (`color=c={bg}:s={width}x{height}:r={fps}:d={duration_secs}`).
- **Duplication Frontend** : `apps/dashboard` et `portail` ont des `package.json` quasi identiques (React 19, Vite 8, Tailwind v4, GSAP, Motion, Three.js, Lottie, HyperFrames). De plus, `apps/dashboard/package-lock.json` est commité dans un membre de workspace npm.

### Plan B — Moteur Artistique / MDE v4 (`packages/artistique`, `scripts/*`)
- **Ce qui produit réellement les vidéos aujourd'hui** :
  - `packages/artistique/src/types.ts` : contrat TypeScript `.mde.json` (`ArtistiqueVideoSpec` / `MdeProjectSpec`).
  - `packages/artistique/src/resolver.ts` : résolveur d'injection de dépendances (`imports.assets`, `imports.web`, `imports.data`, `imports.audio`).
  - `packages/artistique/src/compiler.ts` : compilateur HTML/Tailwind v4 + icônes Lucide SVG + timeline GSAP (13 layouts fixes).
  - `scripts/render-artistique.mjs` : orchestrateur complet (TTS Edge Neural → compilation Tailwind v4 → workers Chrome CDP → pipe JPEG vers FFmpeg → fusion `xfade` par lots de 8 → concat final).
  - `scripts/capture-web.mjs` : capture de sites web via `playwright-core` + Chrome système.
  - `scripts/search-stock-media.mjs` : recherche Wikimedia Commons sans clé API.
- **Faille majeure du Plan B** : totalement déconnecté de SQLite, de `RenderManager`, de `ms-metrics`, du versionnement et de l'UI.

### Packages squelettes ou déconnectés
| Package / App | État réel |
|---|---|
| `packages/shared-schemas/src/index.ts` | 1 ligne (`SHARED_SCHEMAS_VERSION = '0.1.0'`), **0 schéma**. |
| `apps/render-worker/src/index.ts` | 25 lignes d'interfaces TS uniquement, aucun worker exécutable. |
| `packages/media-engine/` | `package.json` seul, aucun dossier `src/`. |
| `packages/scene-library/src/templates.ts` | 4 descripteurs statiques référençant `'remotion'` (non installé). |
| `packages/component-registry/src/registry.ts` | 2 entrées mockées (`SharedButton`, `SharedHero`). |
| `packages/video-engine/src/*` | `brand-kit.ts`, `gsap-bridge.ts`, `profiles.ts` — jamais importés par `render-artistique.mjs`. |

---

## 2. Flux réels observés

1. **Flux Vidéo Réel (MDE v4)** :
   `Agent / Humain` → écrit `*.mde.json` → `MCP render_mde_project` (ou CLI) → `execFileAsync('node', ['scripts/render-artistique.mjs'])` → `resolveMdeProject()` (appelle `capture-web.mjs` en `spawnSync`) → `synthesizeSceneAudio()` (`tts-local.mjs` + `ffprobe`) → `compileTailwind()` → `compileSceneHtml()` → `3 workers Chrome CDP` → `Page.captureScreenshot(jpeg)` → pipe `ffmpeg libx264` → `mergeBatchWithXfade` (lots de 8) → `concat` → `.mp4`.
2. **Flux Control Plane (Rust)** :
   `MCP create_video / create_scene / render_video` → HTTP `127.0.0.1:4789` → `ms-api` → SQLite → `RenderManager::spawn_render` → `ffmpeg lavfi color=...` → `.mp4` (écran uni coloré).

---

## 3. Classification des capacités

| Capacité | État | Justification vérifiée |
|---|---|---|
| Compilation HTML + Tailwind v4 offline | **EXISTANT** | Fonctionnel et testé (`artistique.test.ts`). |
| TTS Neural (Edge) + fallback SAPI + loudnorm | **EXISTANT** | Fonctionnel (`tts-local.mjs`, `render-artistique.mjs`). |
| Cache de scènes par SHA-256 (écriture atomique) | **EXISTANT** | Fonctionnel (`render-artistique.mjs`, commit `78d8cbe`). |
| API Rust + SQLite + Metrics + Analyzer | **EXISTANT** | Bien structuré, compilable, avec migrations et tests. |
| Format `.mde.json` (DI assets/web/data/audio) | **PARTIEL** | Expressif pour slides, mais sans validation Zod ni patch partiel. |
| Serveur MCP (`apps/mcp-server`) | **FRAGILE** | 22 outils dont doublons, chemins Windows hardcodés, rendu bloquant 15 min, 1 Resource, 1 Prompt. |
| Capture Web (`capture-web.mjs`) | **FRAGILE** | Fonctionne mais **zéro protection SSRF**. |
| Rendu vidéo unifié | **FRAGILE** | Dual-Engine Split (Rust `lavfi` vs Node CDP). |
| Scene Graph indépendant de React | **ABSENT** | HTML généré par concaténation de templates dans `compiler.ts`. |
| Timeline indépendante frame-based | **ABSENT** | Animations GSAP hardcodées en secondes dans `compiler.ts`. |
| Quality Engine (détection overflow/orphelins) | **ABSENT** | Aucune vérification visuelle ou structurelle pré-rendu. |
| Sous-titres synchronisés / alignement audio | **ABSENT** | Aucune génération SRT/VTT ni overlay synchronisé. |
| Architecture Multi-Agents & Permissions | **ABSENT** | Non implémenté (à reporter en Horizon 3). |

---

## 4. Audit Performance — Pourquoi le PC a fortement ralenti

### Configuration matérielle mesurée
- **CPU** : `Intel(R) Core(TM) i5-7300U @ 2.60GHz` (**2 cœurs physiques / 4 threads logiques**)
- **RAM** : **7,9 Go**
- **Charge d'un build type (`tailwind-documentary`)** : 24 scènes × ~24s × 30 fps ≈ **17 280 frames 1920×1080**.

### Les 6 goulots d'étranglement identifiés dans le code

1. **Sursouscription CPU massive (`scripts/render-artistique.mjs:36, 260–280`)** :
   - `--concurrency 3` par défaut lance **3 instances complètes de Chrome headless** en parallèle + **3 processus `ffmpeg -c:v libx264 -preset fast`** simultanés.
   - Sans `-threads`, `libx264` alloue par défaut `1,5 × threads logiques = 6 threads` par encodeur → **18 threads d'encodage + 3 navigateurs multi-processus sur 2 cœurs physiques**. Résultat : saturation CPU à 100% et *context-switching* permanent.
2. **Saturation RAM & Swap disque (7,9 Go hôte)** :
   - 3 Chrome headless (~400–700 Mo chacun = 1,5–2,1 Go) + 3 pipelines FFmpeg 1080p + Node + IDE/OS dépassent la RAM physique disponible et déclenchent un swap massif sur le fichier d'échange Windows.
3. **Filtre SVG `<feTurbulence>` plein écran + double `blur-3xl` recalculés à chaque frame (`packages/artistique/src/compiler.ts:482–495`)** :
   - Chaque frame 1920×1080 force Chromium à recalculer 2 halos `blur-3xl` (640px/560px) et un `<svg><filter><feTurbulence type="fractalNoise"/></filter><rect width="100%" height="100%"/></svg>` sur **17 280 frames**. C'est l'opération la plus coûteuse en rasterisation logicielle/iGPU.
4. **Capture 30 fps de ~22 secondes d'images quasi statiques (`scripts/render-artistique.mjs:285–297`)** :
   - Sur une scène de 24s, l'entrée GSAP finit vers `1,2s` et la sortie commence à `23,65s`. Pendant ~22s, seul `#art-progress` (une barre de 6px) bouge, mais le moteur exécute 720 allers-retours WebSocket CDP (`Runtime.evaluate` + `Page.captureScreenshot` JPEG + base64) par scène.
5. **Double encodage & décodage simultané de 8 flux 1080p (`scripts/render-artistique.mjs:318–375`)** :
   - `mergeBatchWithXfade` décode 8 MP4 1080p simultanément en RAM et ré-encode l'intégralité des 8 scènes en `libx264 -crf 18` sans limite `-threads`.
6. **Absence de priorité OS basse & gonflement du cache disque** :
   - Aucune priorité `BELOW_NORMAL` sur Chrome/FFmpeg (l'OS et l'UI deviennent gelés).
   - `.artistique-cache` occupe déjà **898,03 Mo (2 049 fichiers)** sans politique d'éviction LRU/TTL.

---

## 4.bis Audit Synchronisation Audio / Voix / Scènes

L'analyse du pipeline audio/vidéo révèle **5 défauts structurels** expliquant la mauvaise synchronisation entre la voix, les effets sonores, la musique et les scènes :

1. **Silences morts de 5 à 8 secondes par scène (`scripts/render-artistique.mjs:115`, `tailwind-doc.mde.json`)** :
   - La durée de scène est calculée par `Math.max(minDur, Math.ceil((audio.durationSec + 0.9) * 10) / 10)`.
   - Or `tailwind-doc.mde.json` fixe `minDuration: 24..26` alors qu'une voix off française de ~70 mots à `+2%` dure ~16–19s → **5 à 8 secondes de silence vide et d'écran figé** à la fin de presque chaque scène.
2. **Révélation visuelle déconnectée de la narration (`scripts/tts-local.mjs:27–38`, `packages/artistique/src/compiler.ts:500–535`)** :
   - `tts-local.mjs` ignore les événements `WordBoundary` / `SentenceBoundary` fournis par `msedge-tts` et ne conserve que le `.mp3` brut.
   - Sans timestamps de mots/phrases, toutes les cartes, statistiques, lignes de code et barres apparaissent dans les **1,2 premières secondes**, alors que le narrateur en parle pendant les 18 secondes suivantes.
3. **Dérive audio/vidéo cumulative dans `xfade` + `acrossfade` (`scripts/render-artistique.mjs:330–355`)** :
   - `xfadeOffset` utilise `probeDurationSec` (durée conteneur MP4) au lieu d'offsets alignés à la frame exacte ; les échantillons de *priming* AAC (~21 ms par segment) accumulés sur des lots de 8 scènes créent une dérive A/V progressive.
4. **Collisions SFX & doubles fondus de transition (`scripts/render-artistique.mjs:251–258`, `compiler.ts:535`)** :
   - Le SFX (`whoosh-cinematic.mp3`, `impact-bass-1.mp3`) démarre toujours à `t = 0.000s`, en collision directe avec l'`acrossfade` de la scène précédente et le début de la voix (`adelay=200|200`).
   - Le fondu de sortie GSAP (`dur - 0.35`) chevauche le `xfade` FFmpeg (`0.45–0.60s`), générant des frames vides ou fantômes pendant les transitions.
5. **Absence de ducking musical dynamique (`scripts/render-artistique.mjs:391`)** :
   - La musique de fond est mixée à volume constant (`volume=0.09` via `amix`), sans `sidechaincompress` (ducking) quand la voix parle ni fondus d'entrée/sortie propres.

---

## 5. Audit visuel de `productions/tailwind-documentary`

L'inspection directe des captures (`preview/scene-01.png`, `scene-04.png`, `scene-15.png`, `scene-18.png`) explique précisément pourquoi le résultat paraît « moche / slideware » :
1. **Typographie générique & ponctuation orpheline** : police système `Segoe UI` ; sur `scene-01.png`, le `?` se retrouve seul sur la 4e ligne.
2. **Monotonie "PowerPoint"** : les 24 scènes partagent exactement la même structure (badge pilule + H1 + sous-titre + cartes + barre de progression) et la même animation d'entrée, puis restent figées ~22s.
3. **Cadrage web cassé (`scene-15.png`)** : `yPercent: -42` scrolle `tailwindcss.com` en plein milieu d'une grille de logos coupée en deux en haut du cadre.
4. **Code sans coloration syntaxique (`scene-04.png`)** : texte monochrome plat sans numéros de ligne ni mise en évidence de diff.
5. **Graphiques étriqués (`scene-18.png`)** : le label `5ms` tient à peine dans sa barre sur une échelle linéaire 378ms vs 5ms.
6. **Zéro sous-titres synchronisés ni beats visuels** calés sur la narration vocale.

---

## 6. Écarts entre Documentation et Réalité

`docs/ARCHITECTURE.md` affirme l'existence de :
- Windows Job Objects dans `ms-worker-host` → **non implémenté**.
- Token de session local + vérification `Host` dans `ms-api` → **non implémenté** (seul `Origin` est vérifié).
- Worker Node JSON-RPC hébergeant Remotion (`apps/render-worker`) → **stub de 25 lignes**, Remotion non installé.
- Concurrence adaptative pilotée par `ms-metrics` → **non implémenté**.
