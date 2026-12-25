# Marketing Videos — `sub-level/marketing-videos`

1. **Présentation générale** : `https://github.com/sub-level/marketing-videos` — `131★`, licence `MIT`, langage `TypeScript`, dernier push vérifié `2026-10-07`. Pipeline de création vidéo marketing piloté par Claude Code et Remotion.
2. **Architecture technique** : Dépôt de production vidéo avec intégration MCP prête à l'emploi (`.mcp.json.example`) autour de Remotion.
3. **Technologies utilisées** : TypeScript, Remotion, Claude Code, MCP.
4. **Principales innovations** : Configuration MCP reproductible dès le clonage (`.mcp.json.example`) orientée pipeline marketing.
5. **Fonctionnalités réellement implémentées** :
   - Pipeline Claude Code + Remotion.
   - `.mcp.json.example`.
6. **Forces** : Simplicité de mise en route pour un agent externe via MCP.
7. **Faiblesses** : Périmètre étroit (vidéos marketing Remotion) comparé à un moteur multi-layouts + 3D + documentaire.
8. **Limites et problèmes techniques** : Peu de primitives de composition avancées réutilisables.
9. **Qualité de la documentation** : Concise et pratique.
10. **Qualité des tests** : Non auditée en profondeur dans cette passe.
11. **Qualité de l'intégration avec les agents IA** : Bonne (démarrage rapide `.mcp.json.example`).
12. **Fonctionnalités réutilisables dans MDE** : Inspiration pour documenter proprement la connexion MCP dans `llms.txt` et `skills/mde/references/layouts-and-mcp.md`.
13. **Difficulté d'intégration dans MDE** : **Très faible**.
14. **Risques et incompatibilités** : Aucun.
15. **Recommandations** : Conserver le serveur MCP de MDE comme point d'entrée principal et le rendre immédiatement découvrable depuis `llms.txt`.
