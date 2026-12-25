# Audit de l'architecture MDE actuelle (v5)

## Points forts à préserver absolument
- **Injection de dépendances 3 fichiers** : `vision.mde.json` + `tokens.mde.json` + `storyboard.mde.json` résolus par `packages/artistique/src/resolver.ts`.
- **Registre dynamique `LayoutRegistry`** (`layout-registry.ts`) couvrant les familles `editorial-2d`, `cinema-media`, `spatial-3d`, `code-terminal`, `data-viz` et `web-capture`.
- **Validateur bloquant `validateMdeStrict`** (`validate.ts`) : bloque doublons de titres/voix, fuites de méta-prompt, couleurs hors-tokens, imports orphelins et scènes > 6s sans `cues`.
- **Rendu adaptatif & déterministe** (`scripts/render-artistique.mjs`) : `window.seekTo(t)`, concurrence matérielle adaptative (1 worker ≤4 threads / ≤9GB RAM), priorité `BELOW_NORMAL`, cache SHA-256 + purge LRU, Shiki hors-ligne et bibliothèque d'icônes `simple-icons`/`lucide`.
- **Serveur MCP complet** (`apps/mcp-server/src/index.ts`) : découverte (`discover_layouts`, `discover_components`), patchs transactionnels (`apply_patch`, `rollback_mde_revision`), QA DOM et FFprobe.

## Lacunes identifiées (adressées dans cette itération)
1. **Absence de `llms.txt` racine et de hub de skills modulaire** : les 14 skills dans `skills/` sont plats et ne suivent pas encore le routage progressif `skills/mde/SKILL.md` + `references/` + sous-skills.
2. **Absence de planche-contact automatisée** : `render-artistique.mjs --preview-only` génère les PNG individuels, mais pas une grille unique inspectable d'un seul coup d'œil.
3. **Absence de primitives physiques/perceptuelles réutilisables** : pas de `solveSpring`, `mixOklabHex` ni `seededNoise` centralisés dans `@motion-studio/artistique`.
4. **Absence d'alerte de densité textuelle** : `validateMdeStrict` vérifie les cues sur les scènes > 6s mais ne signale pas une surcharge de texte (`> 4.5 mots/s`).
5. **Branche concat finale non-beat dans `render-artistique.mjs`** : la concaténation finale sans musique de fond ne force pas encore l'alignement explicite de fin audio (`apad=whole_dur` + `-t` basé sur la durée vidéo sondée).
