# Spécification du Serveur MCP — Motion Studio

## 1. Choix Technique
- Implémenté dans `apps/mcp-server` avec le SDK officiel TypeScript (`@modelcontextprotocol/sdk`).
- Transports supportés : `stdio` (prioritaire pour les agents locaux, exécutable directement sous Node 24 via `--experimental-strip-types` avec `pathToFileURL` Windows) et Streamable HTTP local.
- Validation stricte des entrées via `packages/shared-schemas` (Zod).
- Client fin de `ms-api` (`http://127.0.0.1:PORT`) : aucune logique métier dupliquée.

## 2. Règles d'Optimisation des Tokens
- **Réponses compactes** : toutes les listes retournent uniquement `(id, name, status, updated_at)` avec pagination (`limit` défaut = 20, max = 100).
- **Identifiants de référence** : jamais de dump complet de scènes, logs ou arborescences dans une réponse d'outil.
- **Resources à la demande** :
  - `motion://workspace/{id}/summary`
  - `motion://project/{id}/summary`
  - `motion://video/{id}/storyboard`
  - `motion://registry/components/index`
  - `motion://skills/registry`
- **Prompts guidés** : `produce-video`, `analyze-external-project`, `diagnose-render-regression`.

## 3. Catalogue des Outils par Domaine (Déploiement Progressif)

### Noyau Phase 6 (prioritaire — workflow de production complet)
- **Workspace** : `list_workspaces`, `get_workspace`, `create_workspace`
- **Projects** : `list_projects`, `create_project`, `connect_external_project`, `inspect_project`, `get_project_context`
- **Videos** : `create_video`, `list_videos`, `get_video_context`, `duplicate_video`
- **Scenes** : `create_scene`, `update_scene`, `reorder_scenes`, `validate_scene`
- **Production** : `create_storyboard`, `preview_video`, `render_video`, `render_html_video`, `render_artistique_video`, `render_mde_project` (format `.mde.json` V4 avec DI, Playwright web captures, 3D Tailwind v4, transitions FFmpeg `xfade` et rendu parallèle `--concurrency 3`), `cancel_render`, `get_render_status`
- **Web & Media Explorer** : `capture_webpage` (Playwright-Core sur Chrome système, captures full-page pour `browser-tour` 3D), `web_search` et `read_webpage` (Wikipédia, ou tout le web avec `BRAVE_SEARCH_API_KEY`), `search_stock_media` et `download_media` (Commons, Openverse, Pexels avec `PEXELS_API_KEY` ; licence relue et fiche écrite). Seules les machines publiques sont accessibles : voir `packages/mde-web`
- **Voiceover / TTS** : `list_voices`, `generate_voiceover` (modes `edge-neural` humain gratuit 40+ langues, `local-offline`, et `external` OpenAI/ElevenLabs)

### Extension Phase 6+ / 7
- **Assets** : `list_assets`, `import_asset`, `analyze_asset`
- **Components** : `search_components`, `analyze_component_similarity`, `propose_component`, `generate_component`, `validate_component`
- **History** : `list_versions`, `compare_versions`, `list_renders`, `get_render_artifact`
- **Monitoring** : `get_system_metrics`, `get_project_metrics`, `compare_performance`, `generate_optimization_report`
- **Skills** : `list_skills`, `get_skill`, `validate_skill`

## 4. Sécurité, Permissions & Résilience
- Contrôle strict des chemins via l'allowlist de `ms-core`.
- Timeouts configurables par outil + support d'annulation (`AbortSignal` → `cancel_render`).
- Journalisation structurée de chaque appel MCP (outil, durée, taille réponse, succès/erreur) dans `agent_sessions`.


## Extensions MDE v5 Agent-First
- **Découverte & Composants** : `discover_components` (`detail: compact|standard|full`), `get_component_spec`, Resource `motion://registry/components` et `motion://capabilities/artistique`.
- **Édition différentielle & Transactionnelle** : `validate_mde`, `patch_mde_scene`, `patch_mde_element`, `update_mde_timeline`, `apply_patch` (`expected_revision` + `REVISION_CONFLICT`), `rollback_mde_revision`.
- **Qualité & Rendu Asynchrone** : `preview_mde_scenes`, `inspect_mde_visual` (Niveau 3 DOM), `audit_mp4_output` (Niveau 4 FFprobe), `render_mde_project` (async), `get_mde_render_status`, `cancel_mde_render`.
- **Pipeline MCP-First MDE v5 (3-file DI, LayoutRegistry, Validation bloquante)** :
  - `init_video_vision` : crée le scaffold 3 fichiers (`vision.mde.json` + `tokens.mde.json` + `storyboard.mde.json`) adapté au brief (zéro édition `.ts`).
  - `discover_layouts` : interroge le `LayoutRegistry` par intention ou famille (`editorial-2d`, `cinema-media`, `spatial-3d`, `code-terminal`, `data-viz`, `web-capture`).
  - `upsert_chapter` : écrit un chapitre modulaire dans `chapters/`, fusionne dans `storyboard.mde.json` et exécute immédiatement `validate_mde_strict`.
  - `validate_mde_strict` : validation pré-rendu bloquante (`DUPLICATE_SCENE_TITLE`, `DUPLICATE_VOICEOVER`, `META_PROMPT_LEAK`, `ORPHAN_IMPORT`, `LONG_SCENE_MISSING_CUES` > 6 s, `OFF_TOKEN_COLOR`, `VISUAL_MONOTONY`).
  - `render_contact_sheet` : génère 1 PNG par scène (`--preview-only`) pour inspection visuelle obligatoire avant rendu 1080p.
  - `build_contact_sheet` : assemble les PNG de preview en une grille unique `contact-sheet.png` via FFmpeg pur (`scripts/contact-sheet.mjs`, zéro dépendance Python).
  - `refine_mde_scene` : boucle rapide 1 scène (patch + `validate_mde_strict` + re-capture `--only-scenes` + régénération de `contact-sheet.png`).
  - `list_style_packs` + ressource `motion://style-packs` : expose 6 Style Packs (`mapper-tech`, `editorial-paper`, `dark-studio-3d`, `product-keynote`, `warm-documentary`, `oxide-terminal`) utilisables via `init_video_vision(style_pack=...)`.
  - **Autopilot modèles légers (v5.4)** : `list_templates` (`motion://templates`), `create_from_template` (6 templates complets), `add_scene_by_intent` (API 5 champs), `autofix_mde` (réparation déterministe + `autoDirector`), `produce_video_pipeline` (tout-en-un `autofix → validate → contact-sheet → render`), et rail `next_step` compact dans les réponses clés.
  - **Format MDE v6** : `migrate_mde_v5_to_v6` (payload unifié `scene.content`), `expand_mde_variants` (`16:9`/`9:16`/`1:1` + `i18n`), et ressource `motion://schema/v6` (`schemas/mde-v6.schema.json`). Support documentaire cinéma : `narrationMode` (`voiceover|silent|clip-audio`), `clipAudio` (ducking FFmpeg), `trimStart`/`playbackRate`/`loop` sur `<video>`, `leadInSec`/`tailSec` par scène, et `soundbeds[]` multi-actes. Support vectoriel & multi-voix (v6.2) : `kinetic-text`, `character-stage` (rig SVG + lip-sync `generateMouthCues`), `characters`, `dialogue[]`, `scene.voice`, et cache LRU auto-dimensionné.
  - `audit_mp4_output(deep=true)` : exécute en pur FFmpeg `silencedetect`, `ebur128` (LUFS) et `freezedetect`.
  - Resource `motion://llms.txt` : expose l'index rapide `llms.txt` (< 50 lignes) pour l'onboarding instantané des agents IA.
  - `extract_video_audio` : extrait l'audio 48 kHz + analyse des pauses vocales d'une vidéo de référence.
  - `search_icons` : recherche dans la bibliothèque d'icônes 3 niveaux (`simple-icons`, `lucide`, cache Iconify). `shiki` et `simple-icons` sont déclarés dans `apps/mcp-server/package.json` pour le typecheck/test CI isolé.

## Projets et espace de travail

Un projet est un dossier. Ces outils passent par l'API locale : le portail et l'IA voient les mêmes projets et la même file.

**Une IA qui n'a ni le code, ni un terminal doit pouvoir faire un film entier avec ces seuls outils.** C'est la règle qui juge un outil. Le serveur dit le chemin court à la connexion (`instructions`) : `project_create` → `atelier_use` → `project_write` → `project_preview` → `project_render` → `project_render_status` → `atelier_save`. `agent-bench.mjs prepare … --mcp-only` le vérifie avec une IA privée du dépôt. Avec `--package`, son dossier est hors du dépôt. Sur GitHub, `check-package.mjs` refuse un logiciel construit dont le MCP ne donne pas la méthode du skill, une de ses pages, ou les questions de critique.

| Outil | Rôle |
| --- | --- |
| `workspace` | Lire ou changer le dossier où naissent les projets ; dit aussi quelle version répond, depuis quel dossier, et prévient si deux copies du programme se mélangent |
| `project_create` | Créer le dossier d'un projet ; rend aussi l'essentiel en dix lignes, les goûts de la personne et les fiches proches de l'atelier, ou « rien de proche » |
| `project_write` | Écrire ou corriger plusieurs fichiers en un appel, tout ou rien ; rend les erreurs de film.json. Texte, code et shaders (`.wgsl`, `.glsl`) sont acceptés. L'état d'avant reste dans `tmp/avant/`. `sorties/` et tout chemin hors du projet sont refusés |
| `project_read` | Lire un texte ou voir une image du projet |
| `project_preview` | Contrôler puis **voir** le film : une seule image avec tous les instants demandés, chacun avec sa scène et sa seconde. `around` rend douze images qui se suivent, pour juger un geste |
| `project_list`, `project_get` | Lister les projets, lire un projet |
| `project_render` | Mettre un projet dans la file |
| `project_render_status` | Suivre ou arrêter un rendu ; `wait_sec` évite les appels répétés, et un rendu fini arrive avec douze images de la vidéo et la liste des éléments de l'atelier à noter |
| `project_share` | Copie légère d'une vidéo finie, dans `partage/` : 10 Mo par défaut, l'original reste entier |
| `check_sound` | Contrôler un son sans l'entendre : volume, crête, silences, fin coupée, et sa forme en chiffres de 0 à 9 |
| `project_prepare_video` | Préparer une vidéo où la personne se filme : silences retirés, vraie voix gardée, passages d'une scène, mots placés, planche quadrillée pour situer le visage, et un premier film.json. `install_hearing` ajoute le programme d'écoute (199 Mo), seulement après le oui de la personne |
| `study_video` | Mesurer une vidéo que la personne aime : rythme des plans, couleurs, place des textes. Écrit `donnees/style.json`. L'allure, jamais le contenu |
| `analyze_rhythm` | Tempo, battements et coups forts d'une musique du projet |

Dans le logiciel téléchargé, le serveur prend FFmpeg, Node et le navigateur du programme (`/api/system`) : la personne n'a rien à installer. `check-package.mjs` le vérifie avec un PATH vide, jusqu'aux images rendues à l'IA.

**La méthode arrive au bon moment**, sans être demandée, lue dans le skill `mde` lui-même (`skills-loader.ts`) :

| Moment | Ce que l'IA reçoit |
| --- | --- |
| `project_create` | L'essentiel en dix lignes, les goûts de la personne, et la page à demander ensuite |
| `get_skill` avec `mde/methode`, une fois | Décider, la vision, les goûts, les règles d'honnêteté, la page `mde/film`, la liste des autres pages |
| `project_preview` | Les images et les cinq questions de critique, puis un simple rappel aux aperçus suivants |
| `project_render_status`, film fini | Les images du film et la façon de livrer |

Les goûts viennent de `VISION.md` à la racine de l'espace de travail, sinon de celui du dépôt. Le reste se demande avec `get_skill` (`mde/recit`, `mde/camera`…).

Chaque outil dit d'abord sa famille, entre crochets (`[Film]`, `[Atelier]`, `[Method]`, `[Sound]`…) : aucun n'est retiré, mais une IA sait lesquels regarder (`families.ts`). Une page demandée par le MCP perd ses liens de fichiers et ce qui ne sert qu'avec le dépôt.

Un ordinateur saturé n'est pas une erreur du film : `project_preview` attend la page, puis le dit en clair et conseille moins de scènes.

### Atelier

Mémoire reliée, commune à tous les projets. Les listes sont courtes : l'IA n'ouvre en entier que ce qui l'intéresse.

| Outil | Rôle |
| --- | --- |
| `atelier_search` | Chercher avant de créer ; rend au plus quelques fiches et la raison de chacune |
| `atelier_read` | Lire une fiche en entier : mode d'emploi, fichiers, liens, histoire |
| `atelier_use` | Copier un ou plusieurs éléments (`ids`) et ce dont il a besoin dans un projet. Rend `scene`, prête pour film.json, et `settings` |
| `project_remarks` | Lire ce que la personne a montré sur l'image (seconde, endroit, mots), puis répondre à chaque remarque |
| `atelier_save` | Ranger ou améliorer un élément, avec ses conditions, ses limites et sa preuve ; l'ancienne version est gardée. Un composant sans `reglages.json` est refusé |
| `atelier_feedback` | Dire si l'élément a donné un bon résultat |
| `atelier_tidy` | Trouver doublons, liens cassés et éléments jamais utilisés, ou archiver |

`preview_mde_scenes` rend `sheet`, une seule image légère avec tous les instants demandés (`at`).

`get_skill` ouvre aussi une page d'un guide : `mde/film`, `mde/recit`, `mde/medias`…
