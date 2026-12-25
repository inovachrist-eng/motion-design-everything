# Motion Lab — `berlinify/motion-lab`

1. **Présentation générale** : `https://github.com/berlinify/motion-lab` — `64★`, **aucune licence déclarée (`no license`)**, langage `TypeScript`, dernier push vérifié `2026-10-25`.
2. **Architecture technique** : **3 pipelines** coexistent (Remotion + Motion Canvas + Satori/resvg), accompagnés de skills Claude Code exploitant FFmpeg (`scdet`, `silencedetect`, `ebur128`).
3. **Technologies utilisées** : TypeScript, Remotion, Motion Canvas, Satori/resvg, FFmpeg, Claude Code Skills.
4. **Principales innovations** : Audit automatisé post-rendu directement via des filtres FFmpeg standards (`scdet` pour les coupes, `silencedetect` pour les blancs, `ebur128` pour la loudness).
5. **Fonctionnalités réellement implémentées** :
   - 3 pipelines (Remotion, Motion Canvas, Satori/resvg).
   - Skills d'audit FFmpeg (`scdet`, `silencedetect`, `ebur128`).
6. **Forces** : QA objectif et automatisable via FFmpeg sans dépendance lourde.
7. **Faiblesses** : **Absence de licence open-source** → aucune copie de code autorisée.
8. **Limites et problèmes techniques** : Maintenir 3 pipelines est trop lourd pour un moteur unifié.
9. **Qualité de la documentation** : Correcte via les skills Claude Code.
10. **Qualité des tests** : Audits FFmpeg pragmatiques.
11. **Qualité de l'intégration avec les agents IA** : Bonne intégration Claude Code.
12. **Fonctionnalités réutilisables dans MDE** : **Uniquement l'idée architecturale** (aucun code copié) de renforcer `scripts/audit-mp4.mjs` avec `scdet` / `silencedetect` / `ebur128` dans une phase ultérieure.
13. **Difficulté d'intégration dans MDE** : **Faible** (réimplémentation propre via FFmpeg déjà présent).
14. **Risques et incompatibilités** : **Risque juridique** si du code était copié (`no license`).
15. **Recommandations** : Ne jamais importer de code depuis ce dépôt ; documenter l'audit FFmpeg comme bonne pratique dans `skills/mde/quality-control/SKILL.md`.
