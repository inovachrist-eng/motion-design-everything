# Organisation du dépôt

Inventaire complet des dossiers à la racine et au premier sous-niveau (relevé initial sur `chore/nettoyage-audit` à partir de `5b43253`, actualisé en `0.7.7` pour les 18 crates Rust).

> Aucun fichier n'est déplacé ni supprimé par ce document. Les actions proposées ci-dessous distinguent les **déplacements sûrs** (risque de casse nul ou mise à jour d'un lien unique) et les **fusions / suppressions à valider humainement**.

## 1. Inventaire des dossiers à la racine

Les tailles et nombres de fichiers correspondent à l'état local du disque au moment de l'audit. Les références ont été comptées via `git grep -lE` dans : `Cargo.toml`, `package.json`, `.github/`, `scripts/`, `crates/`, `packages/`, `apps/`, `docs/`, `.agents/skills/` (hors `README*.md` et `CREDITS.md`, signalés en note si pertinents).

### 1.1 Dossiers suivis par Git

| Dossier | Rôle exact | Suivi Git | Fichiers suivis / disque | Taille disque | Références (`git grep`) |
| --- | --- | --- | ---: | ---: | --- |
| [`.agents/`](../../.agents) | Savoir-faire des agents IA (skills `mde`, `artistique-sdk`, `impeccable`, `media-use`, `logiciel-motion-studio`) | Suivi | 249 / 253 | 4,64 Mo (4 747,9 Ko) | **56 fichiers** (`.agents`:27, `crates`:7, `docs`:15, `packages`:3, `scripts`:4) |
| [`.claude/`](../../.claude) | Configuration Claude Code (`CLAUDE.md`, agents, règles, lien skill) | Suivi | 10 / 10 | 0,01 Mo (10,1 Ko) | **8 fichiers** (`.agents`:1, `crates`:1, `docs`:5, `packages`:1) |
| [`.codex/`](../../.codex) | Hooks Codex (`hooks.json`) | Suivi | 1 / 1 | < 0,01 Mo (1,1 Ko) | **4 fichiers** (`.agents`:3, `docs`:1) |
| [`.github/`](../../../.github) | Workflows CI/CD (`pipeline.yml`, `release.yml`, `benchmark.yml`, `pr-title.yml`) et action composite | Suivi | 5 / 6 | 0,02 Mo | **6 fichiers** |
| [`apps/`](../../apps) | Applications TS : serveur MCP (`mcp-server`) | Suivi | 32 / 239* | 3,01 Mo (3 083,4 Ko) | **30 fichiers** (`apps`:1, `crates`:1, `docs`:24, `package.json`:1, `scripts`:3) |
| [`benchmark/`](../../benchmark) | Protocole de mesure tokens/temps/qualité (`mesure.mjs`, `comparer.mjs`, `schema.sql`, `analysis/`, `baseline/`, `metrics/`, `prompts/`) | Suivi (sauf sorties médias/DB) | 59 / 84 | 50,60 Mo (51 819,4 Ko) | **7 fichiers** (`crates`:2, `docs`:4, `scripts`:1) |
| [`benchmarks/`](../../benchmarks) | Suites JSON des épreuves agent/moteur 3D (`agent-benchmark.json`, `precis-benchmark.json`, `vague-benchmark.json`, `calibration.json`, `inputs/`, `moteur-3d/`, `results/`) | Suivi | 54 / 54 | 8,51 Mo (8 718,8 Ko) | **12 fichiers** (`crates`:1, `docs`:6, `packages`:1, `scripts`:4) |
| [`crates/`](../../crates) | Workspace Rust (18 crates : application egui, moteur 2D, audio pur Rust, mises à jour signées, moteur 3D, langage MDSL, API, DB, installeur, etc.) | Suivi | 213 / 213 | 3,67 Mo (3 763,1 Ko) | **41 fichiers** (`.agents`:2, `Cargo.toml`:1, `crates`:4, `docs`:23, `packages`:5, `scripts`:6) |
| [`docs/`](../../docs) | Documentation, spécifications, architecture, guide visuel et archives | Suivi | 122 / 123 | 29,20 Mo (29 900,4 Ko) | **32 fichiers** (`.agents`:4, `crates`:3, `docs`:20, `packages`:1, `scripts`:4) |
| [`editors/`](../../editors) | Extension VS Code pour `film.mdsl` (`vscode-mdsl`) | Suivi | 6 / 6 | 0,01 Mo (15,3 Ko) | **2 fichiers** (`docs`:2) |
| [`entrainement/`](../../entrainement) | Laboratoire local d'entraînement IA (gitignoré sauf `entrainement/HISTORIQUE.md`) | Partiel (1 suivi) | 1 / 1 019 | 3 818,64 Mo (3,73 Go) | **11 fichiers** (`.agents`:1, `docs`:8, `packages`:1, `scripts`:1) |
| [`examples/`](../../examples) | Projets et scénarios d'exemple | Suivi | 43 / 43 | 6,83 Mo (6 990,4 Ko) | **5 fichiers** (`crates`:1, `docs`:2, `packages`:1, `scripts`:1) |
| [`licenses/`](../../licenses) | Licences tierces (`hyperframes-LICENSE.txt`, `impeccable-LICENSE.txt`, `impeccable-NOTICE.md`) | Suivi | 3 / 3 | 0,02 Mo (23,4 Ko) | **0 dans le périmètre grep** ; référencé dans [`CREDITS.md`](../../CREDITS.md) et `scripts/make-package.mjs` |
| [`packages/`](../../packages) | Moteurs vidéo et schémas TypeScript (workspace npm, 10 paquets) | Suivi | 376 / 383 | 4,69 Mo (4 806,3 Ko) | **85 fichiers** (`.agents`:8, `apps`:8, `crates`:7, `docs`:41, `package.json`:1, `packages`:1, `scripts`:19) |
| [`schemas/`](../../schemas) | Schémas JSON de format interne et liste des mots MDSL | Suivi | 5 / 5 | 0,03 Mo (31,5 Ko) | **18 fichiers** (`apps`:1, `crates`:3, `docs`:12, `packages`:2) |
| [`scripts/`](../../scripts) | Scripts Node de rendu, vérification, bench, empaquetage et synchro docs | Suivi | 44 / 44 | 0,38 Mo (393,5 Ko) | **172 fichiers** (`.agents`:70, `.github`:3, `apps`:2, `crates`:13, `docs`:36, `package.json`:1, `packages`:11, `scripts`:36) |

\* `apps/mcp-server` contient ses dépendances locales / sorties de build non suivies en plus des 32 fichiers suivis.

### 1.2 Dossiers locaux non suivis / caches (gitignorés)

| Dossier | Rôle exact | Suivi Git | Fichiers disque | Taille disque | Références (`git grep`) |
| --- | --- | --- | ---: | ---: | --- |
| `.artistique-cache/` | Cache local du moteur Artistique | Ignoré | 86 | 399,38 Mo (408 969,4 Ko) | **4 fichiers** (`docs`:3, `scripts`:1) |
| `.impeccable/` | État local du skill `impeccable` | Ignoré (config locale) | 2 | < 0,01 Mo (0,3 Ko) | **25 fichiers** (`.agents`:24, `docs`:1) |
| `.media-cache/` | Cache local de médias (`mde8`, `sfx`, `stock`, `web`) | Ignoré | 10 401 | 2 362,63 Mo (2,31 Go) | **9 fichiers** (`docs`:2, `packages`:4, `scripts`:3) |
| `data/` | Données locales d'exécution (`audio`, `cache`, `renders`) | Ignoré | 9 | 0,53 Mo (547,4 Ko) | **6 fichiers** (`.agents`:1, `apps`:1, `docs`:4) |
| `entrainement 6/` | Ancien dossier d'essai local (`caret`, `fabrication`) | Non suivi | 166 | 332,38 Mo (340 356,6 Ko) | **0 fichier** |
| `entrainement 7/` | Ancien dossier d'essai local (`fabrication`, `tiktok`) | Non suivi | 170 | 897,42 Mo (918 954,4 Ko) | **0 fichier** |
| `films/` | Projets locaux privés (`bibliobus-des-collines-2026`) | Ignoré | 83 | 51,33 Mo (52 561,4 Ko) | **16 fichiers** (`.agents`:1, `apps`:3, `crates`:7, `docs`:3, `scripts`:2) |
| `node_modules/` | Dépendances npm du monorepo (321 dossiers au premier niveau) | Ignoré | non compté* | non mesuré* | Géré par `package-lock.json` / `npm ci` |
| `target/` | Artefacts Cargo (`debug`, `release`) + résidus de debug ponctuels (`base-reelle`, `base-reparee`, `essai-app`, `t-jusqua-*`, `reparer.ps1`, `wal-juste`, `wal.py`, `tmp`) | Ignoré | non compté* | non mesuré* | Géré par Cargo |
| `tmp/` | Fichiers temporaires d'essais, bancs, logs, worktrees (`wt-mdsl`, `wt-readme`) | Ignoré | 11 715 | 12 534,09 Mo (12,24 Go) | **24 fichiers** (`.agents`:4, `apps`:2, `crates`:5, `docs`:6, `packages`:2, `scripts`:5) |

\* Parcours récursif interrompu volontairement sur `node_modules/` et `target/` afin d'éviter un blocage E/S (plusieurs dizaines de milliers de petits fichiers).

---

## 2. Inventaire des sous-dossiers de niveau 1

### 2.1 Sous-dossiers suivis par Git (avec taille locale sur disque)

| Chemin | Rôle / contenu | Fichiers suivis | Fichiers disque | Taille disque |
| --- | --- | ---: | ---: | ---: |
| `.agents/skills` | Skills agents (`mde`, `artistique-sdk`, `impeccable`, `media-use`, `logiciel-motion-studio`) | 249 | 253 | 4,64 Mo |
| `.claude/agents` | Définitions d'agents spécialisés (`mesure`, `moteur-rust`, `moteur-web`, `relecture`, `scenes-3d`) | 5 | 5 | 5,1 Ko |
| `.claude/rules` | Règles métier (`interface`, `rendu`, `rust`) | 3 | 3 | 2,0 Ko |
| `.claude/skills` | Pointeur skill `mde` | 1 | 1 | 1,0 Ko |
| `.github/actions` | Action composite `preparer-release` | 1 | 1 | 1,6 Ko |
| `.github/workflows` | Workflows CI (`pipeline.yml`, `release.yml`, `benchmark.yml`, `pr-title.yml`) | 4 | 4 | — |
| `apps/mcp-server` | Serveur MCP TypeScript | 32 | 239 | 3,01 Mo |
| `benchmark/analysis` | Scénarios et films de référence (`nexora-scene-hdr`, `showreel`, etc.) | 45 | 63 | 50,20 Mo |
| `benchmark/baseline` | Rapports de base (`B02`, etc.) | 2 | 3 | 151,3 Ko |
| `benchmark/logs` | Logs locaux (vide) | 0 | 0 | 0 Ko |
| `benchmark/metrics` | Exports métriques (`benchmark.json`, `benchmark.db` local) | 1 | 4 | 197,7 Ko |
| `benchmark/prompts` | Prompts d'essai du benchmark | 4 | 4 | 4,1 Ko |
| `benchmarks/inputs` | Entrées fixes des tâches d'évaluation (petits médias autorisés par `.gitignore`) | 27 | 27 | 8,45 Mo |
| `benchmarks/moteur-3d` | Variantes et scènes du banc moteur 3D | 16 | 16 | 7,2 Ko |
| `benchmarks/results` | Résultats JSON historisés des versions | 7 | 7 | 34,3 Ko |
| `crates/ms-2d` | Moteur 2D / typographie natif Rust (`vello_cpu`, `harfrust`) | — | — | ajout 0.7.6 |
| `crates/ms-agents` | Orchestration des agents et outils IA | 14 | 14 | 218,9 Ko |
| `crates/ms-analyzer` | Analyse de vidéos / plans | 2 | 2 | 14,4 Ko |
| `crates/ms-api` | API HTTP/WS locale (axum) | 5 | 5 | 47,2 Ko |
| `crates/ms-app` | Fenêtre de bureau (egui) | 37 | 37 | 654,7 Ko |
| `crates/ms-audio` | Moteur audio pur Rust (`symphonia`, `realfft`, `ebur128`) | — | — | ajout 0.7.6 |
| `crates/ms-colis` | Installeur / empaquetage Windows | 21 | 21 | 1,23 Mo |
| `crates/ms-core` | Types et utilitaires partagés | 6 | 6 | 16,0 Ko |
| `crates/ms-db` | Persistance SQLite (sqlx) | 12 | 12 | 56,3 Ko |
| `crates/ms-films` | Gestion des projets / bibliothèque de films | 20 | 20 | 307,4 Ko |
| `crates/ms-maj` | Mises à jour signées Ed25519 et packs zstd | — | — | ajout 0.7.5 |
| `crates/ms-mde-core` | Cœur MDE partagé côté Rust | 6 | 6 | 23,2 Ko |
| `crates/ms-mde-lang` | Compilateur `film.mdsl` (zéro dépendance externe) | 28 | 28 | 363,7 Ko |
| `crates/ms-metrics` | Collecte de métriques runtime | 3 | 3 | 35,8 Ko |
| `crates/ms-runtime` | Exécution et supervision des tâches | 7 | 7 | 33,1 Ko |
| `crates/ms-scene` | Moteur 3D Rust | 38 | 38 | 340,6 Ko |
| `crates/ms-style` | Thèmes et styles de l'interface | 11 | 11 | 374,0 Ko |
| `crates/ms-worker-host` | Hôte de workers | 3 | 3 | 22,8 Ko |
| `docs/architecture` | Plans et décisions d'architecture actifs (21 fichiers suivis + ce document) | 21 | 22 | 196,5 Ko |
| `docs/architecture-v8` | Spécifications et rapports v8/v9 (`ARCHITECTURE_V8.md`, `LOT_*_REPORT.md`, `V9_STAGING.md`) | 9 | 9 | 63,4 Ko |
| `docs/archives` | Anciens plans, audits et recherches | 43 | 43 | 309,8 Ko |
| `docs/assets/visual-guide` | Captures et vidéos de démonstration partagées EN/FR | 38 | 38 | 28,55 Mo |
| `docs/son-0.7.1` | Plan de travail son 0.7.1 (`PLAN.md`) | 1 | 1 | 20,1 Ko |
| `editors/vscode-mdsl` | Coloration et snippets VS Code pour `.mdsl` | 6 | 6 | 15,3 Ko |
| `examples/caret` | Exemple de film complet `caret` | 28 | 28 | 6,65 Mo |
| `examples/le-chemin-de-l-eau` | Exemple court | 2 | 2 | 4,3 Ko |
| `examples/losange-cube` | Exemple 3D court | 2 | 2 | 1,5 Ko |
| `examples/premiere-video` | Exemple minimal | 2 | 2 | 1,0 Ko |
| `examples/scenarios` | Scénarios d'exemple | 6 | 6 | 163,1 Ko |
| `examples/visite-3d` | Exemple visite 3D | 1 | 1 | 2,0 Ko |
| `examples/visite-des-effets` | Exemple effets | 2 | 2 | 5,2 Ko |
| `packages/artistique` | Ancien moteur / SDK Artistique (125 suivis) | 125 | 128 | 1,30 Mo |
| `packages/atelier-depart` | Contenu initial de l'Atelier | 157 | 157 | 1,70 Mo |
| `packages/component-registry` | Registre de composants | 6 | 6 | 12,0 Ko |
| `packages/mde-core` | Cœur MDE TypeScript | 23 | 25 | 148,0 Ko |
| `packages/mde-native` | Pont natif MDE | 2 | 2 | 4,2 Ko |
| `packages/mde-qa` | Vérifications qualité automatisées | 5 | 5 | 24,3 Ko |
| `packages/mde-render` | Rendu vidéo/frame | 28 | 28 | 1,28 Mo |
| `packages/mde-stage` | Mise en scène / timeline | 16 | 18 | 170,5 Ko |
| `packages/mde-web` | Rendu / composants web | 11 | 11 | 53,1 Ko |
| `packages/shared-schemas` | Schémas Zod/JSON partagés | 3 | 3 | 14,4 Ko |

### 2.2 Sous-dossiers locaux non suivis (principaux postes de volume)

| Chemin | Fichiers disque | Taille disque | Note |
| --- | ---: | ---: | --- |
| `entrainement/1` | 41 | 170,38 Mo | Anciennes itérations locales |
| `entrainement/2` | 112 | 385,57 Mo | Référencé par un exemple de skill (`.agents/skills/mde/references/page.md`) |
| `entrainement/3` | 677 | 2 899,55 Mo | Référencé par des docs et un test (`packages/artistique/src/__tests__/v65-hardening.test.ts`) |
| `entrainement/4` | 31 | 28,09 Mo | Anciennes itérations locales |
| `entrainement/5` | 156 | 314,32 Mo | Anciennes itérations locales |
| `entrainement/publier` | 1 | 20,71 Mo | Sortie locale de publication |
| `entrainement 6/caret` & `fabrication` | 166 | 332,38 Mo | Non suivi, 0 référence |
| `entrainement 7/fabrication` & `tiktok` | 170 | 897,42 Mo | Non suivi, 0 référence |
| `.media-cache/mde8` | 10 391 | 2 360,38 Mo | Principal poids du cache média |
| `.media-cache/web`, `sfx`, `stock` | 10 | 2,25 Mo | Caches auxiliaires (`stock` vide) |
| `data/audio`, `cache`, `renders` | 6 (+3 racine) | 0,53 Mo | Données locales d'exécution |
| `films/bibliobus-des-collines-2026` | 83 | 51,33 Mo | Film local privé |
| `tmp/` (54 sous-dossiers) | 11 715 | 12 534,09 Mo | Plus gros postes : `essai-app` (3 464,9 Mo), `film-entier` (1 904,5 Mo), `agents` (1 252,8 Mo), `ecoute` (1 037,8 Mo), `bench` (874,3 Mo), `films-essai` (683,2 Mo), `films-16` (650,7 Mo), `tk` (584,5 Mo), `vues` (457,9 Mo), `eau` (313,7 Mo), `moteur` (208,6 Mo), `essai` (175,1 Mo), `banc-2` (109,5 Mo), `banc-projet` (99,4 Mo), `guide3d` (90,4 Mo), `copie-film` (84,5 Mo), `essai3d` (81,3 Mo), `eau2` (72,9 Mo), `wt-mdsl` (71,2 Mo), `wt-readme` (28,3 Mo) |

---

## 3. Arborescence cible simplifiée

Objectif : limiter la racine aux dossiers structurants du dépôt et ranger les archives, benchmarks et fichiers ponctuels dans leur emplacement logique.

```text
motion_dising/
├── crates/        # Workspace Rust (15 crates)
├── apps/          # Applications TS (mcp-server)
├── packages/      # Moteurs vidéo et schémas TS (workspace npm)
├── docs/          # Documentation active, architecture/ et archives/
├── examples/      # Exemples de films
├── benchmarks/    # Benchmarks unifiés (suites JSON + protocole benchmark/)
├── schemas/       # Schémas JSON et mots MDSL
└── scripts/       # Scripts Node d'outillage, CI et empaquetage
```

Les dossiers d'outillage de dépôt restent naturellement à leur place conventionnelle : `.agents/`, `.claude/`, `.codex/`, `.github/`, `editors/`, `licenses/`.  
`VISION.md` reste à la racine : il est lu directement par les skills, `apps/mcp-server/src/skills-loader.ts` et les crates Rust (`ms-films`, `ms-app`).

---

## 4. Plan Avant → Après

### 4.1 Déplacements sûrs

| Avant | Après | Risque | Références à mettre à jour |
| --- | --- | --- | --- |
| `AUDIT_0.5.1.md` (13,5 Ko, racine) | `docs/archives/AUDIT_0.5.1.md` | Très faible (aucun code ni script ne le lit) | **1 seul lien** : [`docs/architecture/plan-et-verite.md`](plan-et-verite.md) ligne 100 (`../../AUDIT_0.5.1.md` → `../archives/AUDIT_0.5.1.md`) |

### 4.2 Fusions et suppressions proposées pour validation humaine

| Avant | Proposition | Taille disque | Références trouvées | Impact / vigilance |
| --- | --- | ---: | --- | --- |
| `benchmark/` + `benchmarks/` | **Fusionner** `benchmark/` dans `benchmarks/protocole/` (ou `benchmarks/session/`) | 50,60 Mo + 8,51 Mo | `benchmark/` : 7 fichiers (`crates/ms-mde-lang/tests/artistique/attendus.json`, `nexora.mdsl`, `scripts/artistique-attendus.mjs`, `docs/`). `benchmarks/` : 12 fichiers (`scripts/agent-bench*.mjs`, `bench-3d.mjs`, `packages/artistique/src/steps7-10.test.ts`, etc.) | Nécessite la mise à jour coordonnée de `attendus.json`, `nexora.mdsl`, `artistique-attendus.mjs` et des docs |
| `docs/architecture-v8/` | **Archiver** dans `docs/archives/architecture-v8/` (hors éventuel document encore actif) | 63,4 Ko (9 fichiers) | `README.md:233`, `README.fr.md:233`, `docs/archives/refonte-mde/PHASE_1_ANALYSE.md:4`, **`packages/mde-core/src/__tests__/core.test.ts:135`** | **Casserait le test** `core.test.ts` qui lit `docs/architecture-v8/ARCHITECTURE_V8.md` en dur ; à mettre à jour en même temps |
| `docs/son-0.7.1/` | **Archiver** `docs/son-0.7.1/PLAN.md` dans `docs/archives/son-0.7.1/` une fois la 0.7.1 livrée | 20,1 Ko (1 fichier) | 1 référence : `docs/SKILLS_SPECIFICATION.md:42` | Vérifier avec le mainteneur si le plan est encore en cours ou clos |
| `entrainement 6/` (local) | **Supprimer** (ou déplacer hors du dépôt) | 332,38 Mo (166 fichiers) | **0 référence** | Non suivi par Git ; gain disque immédiat |
| `entrainement 7/` (local) | **Supprimer** (ou déplacer hors du dépôt) | 897,42 Mo (170 fichiers) | **0 référence** | Non suivi par Git ; gain disque immédiat |
| `tmp/` (local) | **Purger** les essais obsolètes et anciens worktrees (`wt-mdsl`, `wt-readme`) | 12 534,09 Mo (11 715 fichiers) | 24 mentions documentaires/scripts du répertoire générique `tmp/` | Gain disque majeur (~12,2 Go) ; vérifier qu'aucun travail non commité ne reste dans `tmp/wt-mdsl` ou `tmp/wt-readme` |
| `.media-cache/` (local) | **Purger** `.media-cache/mde8/` après validation | 2 362,63 Mo (10 401 fichiers) | 9 fichiers (scripts/packages qui recréent le cache au besoin) | Cache régénérable |
| `.artistique-cache/` (local) | **Purger** après validation | 399,38 Mo (86 fichiers) | 4 fichiers (docs/scripts) | Cache régénérable |
| `films/` (local) | **Conserver ou déplacer hors du dépôt** (selon préférence utilisateur) | 51,33 Mo (83 fichiers) | 16 fichiers (chemins génériques/docs) | Projets privés de l'utilisateur : ne jamais supprimer sans accord explicite |
| `target/` résidus (`base-reelle`, `base-reparee`, `essai-app`, `t-jusqua-*`, `wal*`, `reparer.ps1`, `tmp`) | **Nettoyer** les sous-dossiers/scripts de debug ponctuels | inclus dans `target/` | 0 référence | Ne pas toucher à `target/debug` ni `target/release` si utilisés |
| `entrainement/1..5`, `publier` (local) | **Conserver** `entrainement/3/` tant que `v65-hardening.test.ts` y fait référence ; décider pour `1`, `2`, `4`, `5`, `publier` | 3 818,64 Mo (1 018 fichiers non suivis) | 11 fichiers (dont `packages/artistique/src/__tests__/v65-hardening.test.ts` et `.agents/skills/mde/references/page.md`) | `entrainement/HISTORIQUE.md` est suivi par Git et doit rester |
