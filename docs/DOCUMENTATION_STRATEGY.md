# Stratégie Documentaire & Détection de Dérive — Motion Studio

## 1. Principe
La documentation est traitée comme un artefact produit versionné avec le code. Le fichier machine [doc-map.json](doc-map.json) relie chaque zone du monorepo aux documents impactés.

## 2. Niveaux de Dérive Documentaire
1. **Aucun impact** : refactoring interne ou ajustement CSS sans changement de contrat.
2. **Potentiellement concernée** : ajout d'option ou comportement secondaire.
3. **Probablement obsolète** : changement d'architecture, de flux ou de commande CLI.
4. **Mise à jour obligatoire** : modification d'un schéma MCP, d'un endpoint API, d'une migration SQLite ou d'un prérequis d'installation.

## 3. Contrôles Automatiques (CI Phase 9)
- Validation des liens internes Markdown.
- Vérification de l'existence des chemins référencés.
- Comparaison du diff Git avec `docs/doc-map.json` pour produire un rapport de dérive sur chaque PR.
- Vérification de cohérence des versions (`Cargo.toml`, `package.json`, `.agents/skills/registry.json`).
