---
name: token-efficiency
description: Minimisation structurelle des tokens IA via résumés, pagination et chargement à la demande.
version: 0.1.0
---
# token-efficiency
1. Utiliser `limit` sur tous les `list_*` MCP ; ne jamais charger toute l'arborescence d'un projet.
2. Charger uniquement le skill nécessaire via `get_skill(name)` après consultation de `list_skills`.
3. S'appuyer sur les `compact_summary` et les identifiants de référence.
