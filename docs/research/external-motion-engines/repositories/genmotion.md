# Genmotion — `Afnanksalal/genmotion`

1. **Présentation générale** : `https://github.com/Afnanksalal/genmotion` — `4★`, licence `MIT`, langage `TypeScript`, dernier push vérifié `2026-09-10`. Moteur de motion design déclaratif articulé autour d'un Creative IR.
2. **Architecture technique** : Représentation intermédiaire typée (`docs/IR.md`), workers natifs Skia envoyant les frames vers FFmpeg (`high` = 1920px CRF 14), serveur MCP (`src/mcp.ts`) et skill dédiée (`skills/genmotion/`).
3. **Technologies utilisées** : TypeScript, Skia (workers natifs), FFmpeg, MCP.
4. **Principales innovations** : Creative IR très propre, pistes typées (numérique, couleur perceptuelle, point, rect, discret, plus court angle), timing par ressort physique, chemins SVG mesurés (trim/follow) et compositions imbriquées avec détection de cycles.
5. **Fonctionnalités réellement implémentées** :
   - Creative IR (`docs/IR.md`).
   - Contrats explicites (`CAPABILITY-CONTRACTS.md`) et registre média (`MEDIA-LEDGER.md`).
   - Interpolation perceptuelle, ressorts physiques, ancres partagées et rejet de cycles.
   - Serveur MCP (`src/mcp.ts`) et skill `skills/genmotion/`.
6. **Forces** : Rigueur d'ingénierie remarquable pour un moteur programmable par IA : séparation claire données / temps / rendu, interpolation OKLab et physique réaliste.
7. **Faiblesses** : Faible adoption communautaire (`4★`), coût d'intégration des workers natifs Skia.
8. **Limites et problèmes techniques** : Basculer MDE vers Skia impliquerait une réécriture complète du rendu HTML/Tailwind/Shiki/Three.js existant.
9. **Qualité de la documentation** : Très élevée pour la taille du dépôt (`docs/IR.md`, `CAPABILITY-CONTRACTS.md`, `MEDIA-LEDGER.md`).
10. **Qualité des tests** : Architecture conçue autour de contrats vérifiables.
11. **Qualité de l'intégration avec les agents IA** : Très bonne (`src/mcp.ts` + `skills/genmotion/`).
12. **Fonctionnalités réutilisables dans MDE** :
    - **Solveur de ressort analytique (`solveSpring`)**.
    - **Interpolation couleur perceptuelle OKLab (`mixOklabHex`)**.
    - **Bruit déterministe seedé (`seededNoise`)**.
13. **Difficulté d'intégration dans MDE** : **Faible** pour les primitives mathématiques (`packages/artistique/src/physics.ts`) ; **Élevée** pour le backend Skia (rejeté).
14. **Risques et incompatibilités** : Dépendance native Skia incompatible avec la légèreté CI et Windows sans binaire précompilé.
15. **Recommandations** : Adopter les mathématiques (ressort, OKLab, bruit seedé) et faire évoluer MDE incrémentalement (**ADR-001**).
