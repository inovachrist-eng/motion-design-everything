# Audit comparatif Build & CI/CD — Cargo vs Bazel (Vague B)

> **Règle d'honnêteté & de calibration :** Ce document distingue explicitement **(1) les mesures réelles MDE**, **(2) les études externes documentées**, **(3) les benchmarks commerciaux**, **(4) les fourchettes de gains potentiels qui se chevauchent (NE PAS ADDITIONNER)** et **(5) les objectifs de conception non mesurés**.

---

## 1. Deux problèmes distincts à mesurer séparément

1. **Temps réel de compilation** : travail CPU/GPU/E/S nécessaire pour compiler les crates Rust, paquets TS et paquets release.
2. **Temps d'attente multi-agents IA** : attente pendant laquelle `Claude Code`, `Codex` et `Antigravity` patientent avant que GitHub valide leurs modifications concurrentes.

---

## 2. Mesures réelles CI MDE (`gh run view`)

Mesurées directement sur les exécutions GitHub Actions de `inovachrist-eng/motion-design-everything` :

### `Pipeline` sur `main` (Run `#53242122188`, `push`, 2027-01-02)
- **Durée murale (wall-clock)** : `2 316 s` (**38 min 36 s**)
- **Temps cumulé runners** : `3 954 s` (`65 min 54 s`)
- **Part setup / teardown** : `488 s` (**12,3 %** au global, mais **78,4 %** sur `mcp`, **61,5 %** sur `documentation`, **46,9 %** sur `moteurs`)

| Job | Runner | Total | Setup | % Setup | Goulot principal |
| :--- | :--- | ---: | ---: | ---: | :--- |
| `Départ` | `ubuntu-latest` | 7 s | 4 s | 57,1 % | Checkout + setup |
| `Contrôler · documentation` | `ubuntu-latest` | 13 s | 8 s | **61,5 %** | Checkout + Node |
| `Contrôler · outils de l'IA` (`mcp`) | `ubuntu-latest` | 51 s | 40 s | **78,4 %** | `apt-get install ffmpeg` (15 s) + `rust-toolchain` (10 s) + `npm ci` (6 s) |
| `Contrôler · moteur 3D` | `ubuntu-latest` | 151 s | 37 s | 24,5 % | `cargo build --release -p ms-scene` (86 s) |
| `Contrôler · moteurs vidéo` | `windows-latest` | 192 s | 90 s | **46,9 %** | `choco install ffmpeg` (24 s) + `rust-toolchain` (23 s) + `npm ci` (21 s) + `vitest` (88 s) |
| `Contrôler · programme Rust · Linux` | `ubuntu-22.04` | 193 s | 22 s | 11,4 % | `cargo test --workspace` (87 s) + `clippy` (59 s) |
| `Contrôler · programme Rust · Windows` | `windows-latest` | **506 s** | 100 s | 19,8 % | `clippy` (155 s) + `test` (194 s) + `reference` (53 s) en série |
| `Fabriquer · windows-x64` | `windows-latest` | **959 s** | 94 s | 9,8 % | `cargo build --release` (408 s) + `manifeste` zstd-19 (324 s) + `Paquet` (129 s) |
| **`Fabriquer · linux-x64`** | `ubuntu-22.04` | **`1 610 s`** | 45 s | 2,8 % | **`manifeste` zstd-19 (`1 082 s` / 18 min 02 s !)** + `cargo build --release` (415 s) |
| `Essayer · windows-x64` | `windows-latest` | 146 s | 21 s | 14,4 % | Test E2E rendu (80 s) |
| `Essayer · linux-x64` | `ubuntu-22.04` | 93 s | 8 s | 8,6 % | Test E2E rendu (43 s) |
| `Répéter la release` | `ubuntu-latest` | 30 s | 19 s | **63,3 %** | Téléchargement artefacts (15 s) |

> **Découverte critique Vague B :** Sur `Fabriquer · linux-x64`, `target/release/manifeste` (`crates/ms-maj/src/bin/manifeste.rs:12`) utilise par défaut **zstd niveau 19**, consommant **`1 082 s` (18 min 02 s)** — soit **67 % du job Linux** et **46,7 % de la durée murale totale du Pipeline** ! Un benchmark `--niveau` 3–9 vs 19 est prioritaire.

### `Rapide` sur `0.7.7` (Run `#53237063809`, `push`, 2027-01-02)
- **Durée murale** : `194 s` (**3 min 14 s**)
- **Temps cumulé runners** : `552 s`
- **Part setup / teardown** : **`268 s` (48,6 % !)** — près de la moitié du temps machine est absorbée par la préparation.
- Le découpage Windows (`fenêtre` `106 s` + `programme` `176 s`) valide l'intérêt du parallélisme face aux `506 s` sériels de `Pipeline`.

---

## 3. Études externes documentées & benchmarks commerciaux

- **Étude sur 383 projets Bazel (arXiv)** : accélérations médianes mesurées de **2×, 3,84×, 7,36× et 12,8×** selon le parallélisme, et **4,22× à 4,71×** en build incrémental. *(Étude académique externe.)*
- **Étude réelle 2026 — 141 jobs CI / 12 projets JS/TS (Reptilehaus)** : **25,4 %** du temps total en préparation/nettoyage, **42 s** de setup médian, **43,5 %** sur les jobs < 2 min, **18 %** passent plus de temps à se préparer qu'à travailler. *(Confirmé par nos mesures : **48,6 %** sur `Rapide` et **78,4 %** sur `mcp`.)*
- **Benchmark commercial Bitrise (septembre 2026)** : rapporte **5× à >140×** plus rapide avec cache chaud qu'à froid, jusqu'à **90 %** de réduction avec cache + runners améliorés. *(À interpréter avec prudence.)*

---

## 4. Classements des optimisations (fourchettes non garanties qui se chevauchent — NE PAS ADDITIONNER)

### Top 10 Build global
| Rang | Technique | Gain potentiel (attente) |
| ---: | :--- | :--- |
| 1 | Cache de compilation distant | 40–90 % |
| 2 | Remote Execution distribué | 50–90 % |
| 3 | Builds incrémentaux / ciblés | 30–85 % |
| 4 | Cache de dépendances | 10–40 % |
| 5 | Tests parallélisés et sélectionnés | 30–80 % |
| 6 | Runners plus puissants | 15–50 % |
| 7 | Linker rapide (`mold` / `lld`) | 5–30 % |
| 8 | Réduction des dépendances | 5–30 % |
| 9 | Annulation des anciennes CI | 0–30 % temps gaspillé évité |
| 10 | Optimisation checkout / installation | 5–25 % |

### Top 10 GitHub Actions (objectifs de dimensionnement non additifs)
| Rang | Optimisation | Gain potentiel (attente CI) |
| ---: | :--- | :--- |
| 1 | Remote build cache | 25–90 % |
| 2 | Remote execution / runners distribués | 30–80 % |
| 3 | Cache de compilation persistant | 25–75 % |
| 4 | Parallélisation des tests | 20–70 % |
| 5 | Runners plus puissants | 15–50 % |
| 6 | Builds ciblés par module | 20–60 % |
| 7 | Annulation des anciennes exécutions | 10–40 % temps gaspillé évité |
| 8 | Cache des dépendances | 10–30 % |
| 9 | Checkout optimisé | 2–15 % |
| 10 | Réduction du setup | 5–25 % |

---

## 5. Corrections CI appliquées en Vague A (`.github/workflows/pipeline.yml`)

- Fusion `pipeline.yml` + `rapide.yml` (suppression `rapide.yml`, conservation de `name: Pipeline` pour `release.yml`).
- Ajout de `CARGO_INCREMENTAL: 0` en `env:` global.
- Ajout de `Swatinem/rust-cache@v2` sur **tous** les jobs Cargo (`rust`, `rust-windows`, `mcp`, `moteurs`, `moteur-3d`, `fabriquer`) avec clés distinctes.
- `cargo fmt --all -- --check` exécuté **une seule fois sur Linux**.
- Suppression de `needs: depart` sur les jobs de contrôle (démarrage dès `t=0`).
- Conservation du split Windows `fenêtre` / `programme` avec `clippy` sur chaque tranche.
- Regroupement de `next-version.test.mjs` et `signe-manifeste.test.mjs` dans `depart`.
- Filtrage `changes` doc-only hors `main` / manuel (compatibilité `release.yml` garantie).
- Garde-fou `HEAD~1` pour `check-docs-drift.mjs` (sûr sur le commit unique `Initial release - MDE`).
- Tolérance `skipped` dans `bilan`.

---

## 6. Graphe réel MDE (18 crates Rust + 10 workspaces TS)

Voir la table complète et les dépendances natives (FFmpeg, 8 shaders WGSL dans `ms-scene`, `wgpu`/Mesa Vulkan, SQLite, Playwright/Chromium optionnel) dans la version anglaise [`BUILD_CI_AUDIT.md`](../en/BUILD_CI_AUDIT.md#6-real-mde-module-graph-18-rust-crates--10-ts-workspaces).

**Top 3 candidats pour un prototype Bazel isolé (branche séparée uniquement, jamais sur `main`) :**
1. **`ms-mde-lang`** (0 dépendance externe, 23 `.rs`).
2. **`ms-audio`** (7 crates pur Rust, 0 dépendance C).
3. **`ms-2d`** (8 crates pur Rust).
*(Candidat suivant : `ms-scene` pour les 8 shaders WGSL et l'invalidation multi-crates.)*

---

## 7. Recommandations : `sccache`, `mold`/`lld`, BuildBuddy, Blacksmith, Depot, Buildkite

- **Court terme (faible risque)** : **`sccache`** (cache distant partagé) + **`mold`** (Linux) / **`lld`** (Windows) + réglage `zstd` de `manifeste`.
- **Runners managés** : **Blacksmith** (accélération directe GitHub Actions) ou **Depot** (infrastructure cloud Docker/GHA).
- **Échelle Bazel / distribué** : **BuildBuddy** (cache distant, Remote Build Execution, observabilité open-source) et **Buildkite** (orchestration agents cloud/auto-hébergés).

---

## 8. Architecture cible (`MDE Build Orchestrator`) & feuille de route en 7 étapes

```text
Agents IA (Claude Code · Codex · Antigravity)
                    │
                    ▼
        MDE Build Orchestrator
  (Détection des modifs · Graphe des dépendances · Planification)
            │                       │
            ▼                       ▼
       Build local            Build distant
   (Feedback immédiat)       (Workers cloud)
            └──────────┬────────────┘
                       ▼
             Remote Cache partagé
       (Artefacts compilés et réutilisables)
                       │
                       ▼
              CI GitHub Actions
     (Orchestrateur : tests · sécurité · intégration · releases)
```

1. Mesurer chaque étape CI (réalisé ci-dessus).
2. Vérifier le taux de hit des caches Rust Vague A après fusion.
3. Ajouter builds/tests ciblés par module (et tester `manifeste --niveau` 3–9 vs 19).
4. Tester `sccache` + `mold`/`lld` et réduire les dépendances lourdes.
5. Prototyper Bazel en branche isolée sur `ms-mde-lang`, `ms-audio`, `ms-2d`.
6. Évaluer BuildBuddy / Remote Execution / Blacksmith / Depot / Buildkite.
7. Comparer équitablement **Cargo optimisé vs Bazel vs GitHub Actions actuel** (mêmes modules, machines, cache froid/chaud/modif simple).

### Objectifs de conception (non encore mesurés)
| Palier | Cible | Portée |
| :--- | :--- | :--- |
| Feedback local ciblé | `5–15 s` | Modification simple |
| Validation d'un module | `30–90 s` | Compilation et tests ciblés |
| CI complète | `2–5 min` | Validation globale avec cache chaud |
| Build Release | Selon le moteur | Optimisation et packaging complet |
