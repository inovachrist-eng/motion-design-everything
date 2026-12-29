# Architecture Globale — Motion Studio

## 1. Décision Fondamentale : Option A (Hybride Rust + Node.js)

Motion Studio adopte une architecture à **deux plans complémentaires** :

1. **Control Plane & OS Runtime (Rust — `MotionStudio.exe`)**
   - Un seul exécutable Windows léger (sans console en production via `windows_subsystem = "windows"`).
   - Icône dans la zone de notification Windows (`tray-icon` + `muda`) permettant d'ouvrir l'interface, consulter l'état et arrêter proprement.
   - Serveur HTTP + WebSocket/SSE (`axum` + `tokio`) lié strictement à `127.0.0.1:PORT`.
   - Propriétaire exclusif de SQLite (`sqlx`), de la file de jobs, des logs structurés (`tracing`), du monitoring Windows (`ms-metrics`) et de la sécurité des chemins.
   - Superviseur de processus (`ms-worker-host`) utilisant les **Windows Job Objects** pour garantir qu'aucun processus enfant (Node.js, Chromium, FFmpeg) ne reste orphelin.

2. **Creative & Render Plane (Node.js — Worker managé + Dashboard React)**
   - **Dashboard (`apps/dashboard`)** : React 19 + Vite 8 + TypeScript + Tailwind CSS v4, servi directement par `MotionStudio.exe`.
   - **Render Worker (`apps/render-worker`)** : lancé à la demande par Rust (avec idle timeout configurable), communiquant en JSON-RPC sur stdio/IPC local. Héberge **Remotion** (+ adaptateur optionnel **HyperFrames**) et l'ensemble des bibliothèques créatives JS/TS.

## 2. Cartographie des Bibliothèques Frontend & Vidéo

Toutes les bibliothèques installées dans `apps/dashboard` trouvent leur place exacte sans duplication :

| Bibliothèque | Rôle dans le Dashboard (`apps/dashboard`) | Rôle dans le Moteur Vidéo (`packages/video-engine`) | Orchestration Rust |
|---|---|---|---|
| **GSAP + `@gsap/react`** | Scrubbing timeline, courbes d'easing interactives | Timelines complexes & kinetic typography synchronisées frame-par-frame (`tl.progress(frame / totalFrames)`) | Profil de rendu, métriques par frame |
| **Motion** | Transitions d'interface, modals, drawers, micro-interactions | Transitions déclaratives de composants UI dans les démos produit | Compilé par Vite/Remotion |
| **Three.js** | Prévisualisation 3D & inspecteur de caméra | Scènes 3D déterministes pilotées par numéro de frame | Monitoring GPU/VRAM/RAM + limite de concurrence |
| **Lottie** | Prévisualisation d'assets vectoriels | Animations vectorielles JSON synchronisées à la frame | Indexation & cache SHA-256 |
| **Lucide** | Jeu d'icônes unique (`currentColor`) | Icônes vectorielles nettes jusqu'en 4K | Indexation registre |
| **Tailwind CSS v4** | Design system complet Bleu/Vert/Noir | Styling des scènes & templates avec injection dynamique des tokens BrandKit | Stockage BrandKit en SQLite |
| **FFmpeg** | — | Encodage final, proxies, concaténation de scènes cachées, audio | Piloté directement par Rust |

## 3. Sécurité Locale

- Bind exclusif sur `127.0.0.1` (jamais `0.0.0.0` par défaut).
- Token de session local généré au démarrage + vérification stricte des en-têtes `Host` et `Origin` (anti-CSRF / anti-DNS rebinding).
- Validation canonique des chemins + **allowlist explicite** des dossiers de projets connectés (protection path traversal).
- Isolation d'exécution : le code généré par les agents IA (scènes, composants) s'exécute uniquement dans le worker Node.js non privilégié, jamais dans le runtime Rust.

## 4. Design System (Adapté de `vision-frontend`)

- **Palette** :
  - Surfaces sombres techniques : `#090A0D` (canvas), `#111318` (panneaux), `#181B22` (cartes), bordures `rgb(255 255 255 / 8%)` et `16%`.
  - **Bleu structurant** (`#3B82F6` / `#2563EB`) : navigation active, sélection timeline, focus, série principale de charts.
  - **Vert opérationnel** (`#10B981` / `#22C55E`) : état sain, progression active, rendus réussis, gains de performance.
  - Sémantique stricte : ambre (attente/avertissement), rouge (erreur/régression).
- **Règles héritées de `vision-frontend`** : rayons stricts (`0`, `6px`, `12px`, `full`), bordures `1px` avant ombres, glassmorphisme limité aux surfaces flottantes (jamais 2 couches, fallback opaque), icônes `lucide-react` uniquement, loaders gris neutres, charts Recharts alimentés exclusivement par des données réelles, accessibilité WCAG 2.2 AA.


## 5. Évolution MDE v5 & Unification Rust ↔ Artistique
- `crates/ms-worker-host/src/lib.rs` délègue désormais les scènes Artistique (`voiceover` / `renderer: "artistique"`) à `scripts/render-artistique.mjs` (avec fallback `lavfi`).
- `crates/ms-api/src/lib.rs` valide l'en-tête `Host` (anti-DNS-rebinding) et `X-Motion-Studio-Token` lorsque `MOTION_STUDIO_SESSION_TOKEN` est défini.
- Documentation détaillée : `docs/architecture/mde-engine.md`, `docs/architecture/master-step-plan.md`, `docs/architecture/transitions-plan.md`.

## Films, file des rendus et portail

- `crates/ms-films` : trouve les projets de l'espace de travail, dessine leurs images, tient la file des rendus et sait où sont le moteur et ses outils (`places.rs`), dans le dépôt comme dans le paquet téléchargé.
- `crates/ms-api/src/films.rs` : `/api/films`, `/api/queue`, `/api/renders`, `/api/film-workspace`, `/api/system` (outils, dossiers, et `moved_from` quand le programme a changé de dossier : le portail propose alors de refaire la connexion). `/api/ws` envoie la charge du PC et chaque changement de la file.
- `crates/ms-films/src/atelier.rs` : l'atelier, mémoire commune aux films. Vide à l'installation. Les fichiers font foi (`<type>s/<id>/<id>.md`, `journal.jsonl`, `versions/`, `usages/`, `manques.jsonl`) ; la vie d'un élément se calcule de ses usages, de ses résultats et de ses voisins. `memory.rs` relit les projets : ce qui y est écrit à la main, et ce qui a servi ensemble. `packages/atelier-depart` est la bibliothèque du logiciel : cherchée avec la mémoire, jamais copiée dedans.
- `crates/ms-films/src/journal.rs` et `remarks.rs` : ce que fait l'IA, montré en direct, et ce que la personne montre sur l'image.
- `crates/ms-colis` : l'installeur Windows. Le paquet compressé est posé à la fin du programme (`colis.rs`), avec sa version et sa somme de contrôle. `place.rs` prépare le nouveau dossier à côté puis échange les deux : une coupure laisse l'ancienne version. `systeme.rs` tient l'inscription dans Windows, les raccourcis et la fermeture propre du programme. Sans colis, le même programme est `Desinstaller.exe`. En silence : `--silencieux --dossier X [--bureau] [--desinstaller]`.
- `crates/ms-style` : couleurs, polices, icônes et mouvements communs à l'application et à l'installeur.
- `crates/ms-runtime/src/diary.rs` et `crates/ms-metrics/src/session.rs` : le journal de chaque utilisation. Voir [`OBSERVABILITY.md`](OBSERVABILITY.md).
- [`docs/architecture/skills.md`](architecture/skills.md) : comment le savoir est rangé, et d'où il vient.
- `packages/artistique/src/scene-react.ts` : une scène `.tsx` devient une page, dessinée à partir de `t`.
- `packages/artistique/src/scene-use.ts` : une scène faite de composants réglés dans le JSON (`use`, `props`, `layers`). Chaque composant décrit ses réglages dans `reglages.json` ; ils sont contrôlés avant toute image.
- `crates/ms-scene` : le programme `moteur-3d`, qui dessine les scènes `scene-3d` et les donne à FFmpeg. Voir [moteur-3d.md](architecture/moteur-3d.md).
- `crates/ms-api/src/portal.rs` : le portail compilé, inclus dans l'exécutable.
- Les types TypeScript de `portail/src/services/api/types/` sont écrits par `cargo test -p ms-films` ; la CI échoue s'ils diffèrent.

Au démarrage, un rendu interrompu reprend sa place dans la file. Le nombre de rendus simultanés suit le processeur et la mémoire, ou le réglage de la personne. Un rendu qui échoue donne les mots du moteur, jamais une vidéo de remplacement.
