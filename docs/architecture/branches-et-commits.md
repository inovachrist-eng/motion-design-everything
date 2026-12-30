# Audit des branches distantes et de l'historique récent de `main`

Ce document consigne l'état des branches distantes (`origin/*`), l'analyse des commits récents sur `main` (au commit `5b43253`) et les règles non destructives adoptées pour la suite.

Voir aussi :
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md)
- [`.github/pull_request_template.md`](../../.github/pull_request_template.md)
- [`.github/workflows/pr-title.yml`](../../.github/workflows/pr-title.yml)

---

## 1. Tableau des branches distantes

Relevé effectué avec :
- `git for-each-ref --sort=-committerdate refs/remotes/origin/ --format="%(refname:short)|%(objectname:short)|%(committerdate:short)|%(subject)"`
- `git branch -r --merged main`
- `git rev-list --left-right --count main...<branch>` pour les branches non mergées

*(Le pointeur symbolique `origin/HEAD -> origin/main` est exclu du tableau.)*

| Branche | Dernier SHA | Date | Message du dernier commit | Mergée dans `main` | Recommandation (sans suppression automatique) |
|---|---|---|---|---|---|
| `origin/main` | `5b43253` | 2026-12-30 | `Merge pull request #16 from inovachrist-eng/feat/son-0.7.1` | Oui (cible) | Conserver — branche principale, jamais de force-push ni de réécriture |
| `origin/feat/son-0.7.1` | `fe8ab42` | 2026-12-30 | `fix(mcp): handle cross-drive paths in film-sound inside() on Windows` | Oui | Élaguer plus tard après accord utilisateur (mergée via PR #16) |
| `origin/bench/actions-mdsl` | `093e845` | 2026-12-30 | `ci(benchmark): refaire l'essai NEXORA dans GitHub Actions` | Non (1 en avance / 18 en retard) | Vérifier l'essai CI NEXORA avant de décider de conserver, archiver ou supprimer |
| `origin/feat/mdsl-seul-format` | `eb2e3be` | 2026-12-29 | `fix: the scene the atelier gives is accepted as it is` | Oui | Élaguer plus tard après accord utilisateur (mergée via PR #14) |
| `origin/docs/video-anglaise` | `f9c6eb5` | 2026-12-29 | `docs: Caret, the new video in English, opens the README` | Oui | Élaguer plus tard après accord utilisateur (mergée via PR #13) |
| `origin/fix/permis-promesses` | `5299004` | 2026-12-29 | `test: a link that cannot be made fails everywhere but on Windows` | Oui | Élaguer plus tard après accord utilisateur (mergée dans `main`) |
| `origin/essai/dsl-mde` | `d826821` | 2026-12-29 | `feat: the MDE language speaks French and English, a change made by hand is never written over, and version 0.6.0` | Oui | Élaguer plus tard après accord utilisateur (mergée via PR #11) |
| `origin/fix/v0.5.1-overhaul` | `648cc18` | 2026-12-29 | `docs: version 0.5.1 is published` | Non (1 en avance / 45 en retard) | Inspecter `648cc18` (probablement antérieur/obsolète depuis v0.5.1) avant toute décision |
| `origin/dsl-mde` | `d36a991` | 2026-12-29 | `docs(skill): la page du guide dit où trouver les lignes à corriger avant le rendu` | Oui | Élaguer plus tard après accord utilisateur (mergée via `b525cf3`) |

> **Note** : aucune branche distante n'a été supprimée durant cet audit. Toute suppression devra être explicitement validée par l'utilisateur.

---

## 2. Analyse de l'historique récent de `main`

Relevés effectués sur les 45 derniers commits non-merge (`git log --oneline --no-merges -n 45 main`) et les 10 derniers commits de merge (`git log --oneline --merges -n 10 main`).

### a) Commits de merge et bruit d'aller-retour
Les fusions récentes utilisent majoritairement des *merge commits* classiques (`--merge`) plutôt que du *squash*, ce qui laisse des merges imbriqués et du bruit d'intégration dans l'historique de `main` :
- `5b43253` — `Merge pull request #16 from inovachrist-eng/feat/son-0.7.1` (fusion classique au lieu de `--squash`).
- `153655a` — `chore: integrate sound catalogs commit 135534b with 0.7.2 English-only MDSL` (merge d'intégration interne dans la branche avant la PR).
- `6a3fc23` — `chore: merge origin/main (0.7.2 English-only MDSL) and prepare release 0.7.3` (back-merge de `origin/main` dans une branche de feature).
- `861214f` (`PR #18`), `74567f4` (`PR #14`), `bdb1d55` (`#13`), `113cb11` (`PR #11`), `b525cf3` (`dsl-mde`) — série de commits de merge conservant les commits intermédiaires.

### b) Messages vagues ou bilingues (mélange FR/EN)
- **Alternance français / anglais** sur des commits consécutifs :
  - `135534b` `feat(son): sons des catalogues libres, genres, cues sur mot ou temps, vérification et crédits` (FR) juste avant `fe8ab42` `fix(mcp): handle cross-drive paths in film-sound inside() on Windows` (EN).
  - `0e645f7` / `42dc185` (`docs(skills)` / `docs(son)` en FR) voisins de `4c1c5b1` / `81ac7b2` (EN).
  - `8ff9dcf` `feat(langage): l'extension des fichiers est .mdsl` (FR) voisin de `d7ada3b` `feat: a monospace typeface for films...` (EN).
- **Messages trop vagues ou fourre-tout** :
  - `66250cb` `docs: version 0.7.1` (ne décrit pas le contenu documentaire).
  - `1c5bf4f` `fix: 0.7.2, film.mdsl in English only and the audit of 0.7.0` (regroupe plusieurs sujets hétérogènes et une version).
  - `eb2e3be` `fix: the scene the atelier gives is accepted as it is` (sans scope ni cause racine explicite).

### c) Correctifs en série immédiatement après un `feat:`
Plusieurs fonctionnalités arrivent sur `main` accompagnées de séries de `fix:`/`docs:`/`test:` qui auraient pu être regroupés dans une seule PR squashée :
- Série `feat(son)` / `0.7.1` : `de82c63` → `8194d8d` → `c4c8c9b` → `72f97b4` → `81ac7b2` → `4c1c5b1` → `33faeab` → `66250cb` → `a3046a8` → `1c5bf4f` → `135534b` → `fe8ab42`.
- Série `film.mdsl` seul format (`0.7.0`) : `16329ce` `feat: film.mdsl is the only format of a film, and version 0.7.0` suivi immédiatement de `03c1e3f` (`docs`), `a04209b` (`ci`), puis `eb2e3be` (`fix`).
- Série langage MDE initial : `d21147f` `feat: le langage MDE, film.mde se compile en film.json` suivi de `d6ff036`, `6b7597a`, `8ff9dcf`, `8b27772`.

---

## 3. Pourquoi ne PAS réécrire l'historique de `main`

L'historique existant de `main` **ne doit pas** être réécrit (ni `git rebase`, ni `git filter-repo`, ni `git push --force`) :
- Des tags de version et des releases GitHub publiées s'appuient sur cet historique :
  - Tags présents localement : `v0.7.0`, `v0.6.0`, `v0.5.1`, `v0.5.0`, `v0.4.0`, `v0.3.0`, `v0.2.0`, `v9`.
  - Releases / versions publiées récentes sur GitHub : `v0.7.0`, `v0.7.2` (liée à `1c5bf4f`), `v0.7.3` (liée à `6a3fc23`).
- Une réécriture invaliderait tous les SHA référencés dans les Pull Requests, issues, notes de version et clones existants.

---

## 4. Plan d'action non destructif

1. **Squash-merge par défaut** : fusionner toutes les PR vers `main` avec *Squash and merge* (`gh pr merge --squash`) pour produire un seul commit propre par PR.
2. **Contrôle automatique des titres de PR** : le workflow [`.github/workflows/pr-title.yml`](../../.github/workflows/pr-title.yml) vérifie le format Conventional Commits (`feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `perf`, `ci`, scope optionnel, `!` optionnel).
3. **Modèle de PR standardisé** : [`.github/pull_request_template.md`](../../.github/pull_request_template.md) impose le résumé, le type de changement, la liste de vérification et les risques / éléments non testés.
4. **Règles documentées** : [`CONTRIBUTING.md`](../../CONTRIBUTING.md) rappelle la convention de nommage, le regroupement en une PR squashée et l'interdiction de force-push sur `main`.
5. **Élagage futur (après accord explicite)** : une fois validé par l'utilisateur, les 6 branches déjà mergées (`feat/son-0.7.1`, `feat/mdsl-seul-format`, `docs/video-anglaise`, `fix/permis-promesses`, `essai/dsl-mde`, `dsl-mde`) pourront être supprimées sur `origin`. Les 2 branches non mergées (`bench/actions-mdsl`, `fix/v0.5.1-overhaul`) restent à examiner individuellement avant toute décision.
