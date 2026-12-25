# ADR-002 : Skills modulaires `skills/mde/` et `llms.txt` racine

- **Statut** : Accepté
- **Date** : 2026-12-25

## Contexte
Les 14 skills existants dans `skills/` couvrent des domaines variés, mais un agent entrant n'a pas de point d'entrée ultra-court (`llms.txt`, pattern `givemotion`) ni de hub progressif découpé en `references/` + sous-skills (pattern `hyperframes`).

## Décision
1. Ajouter un fichier `llms.txt` concis (< 50 lignes) à la racine du dépôt et l'exposer via la ressource MCP `motion://llms.txt`.
2. Ajouter `skills/mde/SKILL.md`, 4 fichiers dans `skills/mde/references/`, et 5 sous-skills thématiques (`composition`, `animation`, `vector-design`, `storytelling`, `quality-control`).
3. Enregistrer `mde` et les 5 sous-skills dans `skills/registry.json` **sans supprimer ni casser les 14 entrées existantes**.

## Conséquences
- **Positives** : onboarding LLM minimal en tokens, routage progressif par discipline, compatibilité totale avec `apps/mcp-server/src/skills-loader.ts` et `docs/doc-map.json`.
- **Compromis** : maintenir `docs/SKILLS_SPECIFICATION.md` synchronisé avec le registre.
