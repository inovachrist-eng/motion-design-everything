# givemotion — `givemotion/givemotion`

1. **Présentation générale** : `https://github.com/givemotion/givemotion` — `616★`, licence `MIT`, langage `JavaScript`, dernier push vérifié `2026-12-17`. Générateur vidéo autonome **zéro dépendance npm**.
2. **Architecture technique** : Architecture minimaliste orientée blocs HTML (`blocks/*.html`), rendu incrémental par segments (`src/parts.js`), fichier de découverte IA (`llms.txt`) et boucle `check` + `snapshot`.
3. **Technologies utilisées** : JavaScript pur (0 dépendance npm), HTML, skills IA.
4. **Principales innovations** : `llms.txt` concis à la racine, **re-rendu incrémental de 1–2s par partie** (`src/parts.js`), et boucle de vérification ultra-rapide `check` + `snapshot`.
5. **Fonctionnalités réellement implémentées** :
   - `llms.txt` de découverte agent.
   - `src/parts.js` (découpage incrémental).
   - 12 styles, 22 blocs HTML (`blocks/*.html`).
   - Skill `skills/givemotion/`.
6. **Forces** : Simplicité radicale, zéro dépendance, démarrage instantané pour un LLM grâce à `llms.txt`.
7. **Faiblesses** : Moins riche en 3D, syntax highlighting VS Code (Shiki) ou orchestration multi-couches que MDE.
8. **Limites et problèmes techniques** : Le rendu incrémental pur HTML suppose une isolation stricte des segments.
9. **Qualité de la documentation** : Excellente pour les agents IA via `llms.txt`.
10. **Qualité des tests** : Orientée boucle `check` + `snapshot`.
11. **Qualité de l'intégration avec les agents IA** : Référence du secteur pour l'onboarding LLM minimaliste (`llms.txt`).
12. **Fonctionnalités réutilisables dans MDE** :
    - **`llms.txt` racine (< 50 lignes)** exposé aussi en ressource MCP `motion://llms.txt`.
    - Boucle de feedback visuel rapide (complétée par `scripts/contact-sheet.mjs`).
13. **Difficulté d'intégration dans MDE** : **Très faible**.
14. **Risques et incompatibilités** : Aucun pour `llms.txt` ; le cache SHA-256 par scène de MDE couvre déjà une partie du rendu incrémental.
15. **Recommandations** : Adopter immédiatement `llms.txt` et la ressource MCP `motion://llms.txt` (**ADR-002**).
