# HyperFrames — `heygen-com/hyperframes`

1. **Présentation générale** : `https://github.com/heygen-com/hyperframes` — `113 721★`, licence `Apache-2.0`, langage `TypeScript`, dernier push vérifié `2026-12-25`. Plateforme de référence HTML → vidéo pilotée par GSAP et agents IA.
2. **Architecture technique** : Timelines GSAP en pause (`window.__timelines`), skills modulaires (`skills/hyperframes/references/`), `skills-manifest.json`, `registry/`, et `themes/`.
3. **Technologies utilisées** : TypeScript, HTML/CSS, GSAP, manifeste de skills JSON.
4. **Principales innovations** : **Architecture de skills progressive** (`SKILL.md` léger + `references/` spécialisés + `skills-manifest.json`), et contrôle déterministe de timelines GSAP mises en pause.
5. **Fonctionnalités réellement implémentées** :
   - `window.__timelines` (GSAP en pause).
   - `skills/hyperframes/references/`.
   - `skills-manifest.json`, `registry/`, `themes/`.
6. **Forces** : Adoption massive, organisation exemplaire des skills pour ne pas saturer le contexte LLM, modèle de rendu déterministe très proche de MDE (`window.seekTo(t)`).
7. **Faiblesses** : Orienté écosystème HeyGen pour certaines intégrations média.
8. **Limites et problèmes techniques** : Moins axé sur la validation bloquante multi-actes et l'architecture 3 fichiers DI propre à MDE v5.
9. **Qualité de la documentation** : Exceptionnelle (références découpées par sujet).
10. **Qualité des tests** : Écosystème mature et largement éprouvé.
11. **Qualité de l'intégration avec les agents IA** : Référence absolue du marché pour la découverte progressive des skills.
12. **Fonctionnalités réutilisables dans MDE** :
    - Pattern **`skills/mde/SKILL.md` + `references/` + sous-skills** (**ADR-002**).
    - Compatibilité conceptuelle avec le contrat `window.seekTo(t)` déjà utilisé dans MDE.
13. **Difficulté d'intégration dans MDE** : **Très faible** (aligné à 100 % avec `skills/registry.json` et `apps/mcp-server/src/skills-loader.ts`).
14. **Risques et incompatibilités** : Aucun ; ne pas dupliquer le runtime HyperFrames dans MDE.
15. **Recommandations** : Adopter intégralement le **pattern de skills modulaires** pour `skills/mde/` (**ADR-002**).
