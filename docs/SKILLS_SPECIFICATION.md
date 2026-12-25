# Spécification des Skills IA — Motion Studio

## 1. Architecture Progressive des Skills
Inspirée de `vision-frontend` et compatible avec les formats standards d'Agent Skills :
- **Jamais de fichier monolithique** : chaque skill possède un `SKILL.md` concis (< 80 lignes) avec frontmatter YAML (`name`, `description`, `version`), des conditions d'utilisation claires et un tableau de routage vers `references/`.
- **Registre central** : `skills/registry.json` permet aux agents (et à `list_skills`) de découvrir les skills disponibles sans charger leur contenu.

```text
skills/
├── registry.json
└── <skill-name>/
    ├── SKILL.md
    ├── references/
    └── examples/
```

## 2. Les 12 Skills Spécialisés

| # | Nom du Skill | Responsabilité principale |
|---|---|---|
| 1 | `motion-art-direction` | Brief, direction artistique, typographie, couleurs, cohérence visuelle |
| 2 | `project-analysis` | Analyse React/Vite externe, extraction BrandKit, inventaire composants & assets |
| 3 | `storyboard-architect` | Découpage narratif, durées, rythme, transitions, structure des scènes |
| 4 | `remotion-engineering` | Compositions Remotion, timelines, FPS, profils et optimisations de rendu |
| 5 | `motion-animation` | GSAP, Motion, courbes d'easing, interpolations, kinetic typography |
| 6 | `three-dimensional-motion` | Three.js déterministe, caméras, lumières, optimisation GPU/VRAM |
| 7 | `component-intelligence` | Scoring de similarité, normalisation, adaptateurs, registre partagé |
| 8 | `video-quality-control` | Contrôle visuel, textes coupés, composition, audio, validation exports |
| 9 | `performance-optimization` | Analyse des métriques, détection de régressions, recommandations justifiées |
| 10 | `token-efficiency` | Gestion du contexte, chargement sélectif, réponses compactes, réutilisation |
| 11 | `motion-studio-workflow` | Cycle de vie complet des productions via MCP, versions immuables, erreurs |
| 12 | `documentation-maintenance` | Maintien README/Changelog/Docs, détection de dérive code ↔ doc |
| 13 | `artistique-sdk` | Compositions déclaratives `@motion-studio/artistique` V4 (`.mde.json`, DI, Tailwind CSS v4 3D, Lucide SVG, GSAP, Edge Neural TTS, `xfade`) |
| 14 | `documentary-director` | Réalisation documentaire & haute rétention (structure en 6 actes, règle anti-monotonie, captures Playwright, moods d'époque) |
