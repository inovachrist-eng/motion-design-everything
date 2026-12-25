# Architecture cible proposée — MDE v5.1 (incrémentale)

L'architecture conserve intégralement la séparation en 9 couches existante et ajoute trois piliers ciblés sans casser aucune API :

1. **Découverte IA progressive (`llms.txt` + `skills/mde/`)**
   - `llms.txt` à la racine (< 50 lignes) + ressource MCP `motion://llms.txt`.
   - `skills/mde/SKILL.md` (hub léger) → `references/{architecture,schema-reference,layouts-and-mcp,rendering-and-qa}.md` + 5 sous-skills spécialisés (`composition`, `animation`, `vector-design`, `storytelling`, `quality-control`).
   - Les 14 skills existants dans `skills/registry.json` sont **préservés** sans régression.
2. **Primitives mathématiques & perceptuelles (`packages/artistique/src/physics.ts`)**
   - `solveSpring` (ressort amorti analytique 100 % déterministe).
   - `mixOklabHex` (interpolation couleur perceptuelle OKLab évitant les boues grises entre teintes complémentaires).
   - `seededNoise` (bruit pseudo-aléatoire pur fonction de `(seed, x)`).
3. **Boucle QA rapide (`contact-sheet.mjs` + `TEXT_DENSITY_HIGH` + auto-align audio)**
   - `scripts/contact-sheet.mjs` assemble les PNG de preview en une planche-contact via FFmpeg (0 dépendance Python).
   - Outil MCP `build_contact_sheet` exposant la génération directement aux agents.
   - Alerte non bloquante `TEXT_DENSITY_HIGH` (`> 4.5 mots/s`) dans `validateMdeStrict`.
   - Alignement automatique de la fin audio sur la durée vidéo dans la branche concat finale non-beat de `scripts/render-artistique.mjs`.
