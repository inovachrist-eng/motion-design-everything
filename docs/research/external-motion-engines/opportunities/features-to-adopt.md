# Fonctionnalités à adopter (P0 / P1)

Chaque fonctionnalité retenue résout un besoin réel de MDE avec une complexité faible et zéro nouvelle dépendance lourde.

| Priorité | Fonctionnalité | Inspiration | Implémentation MDE | Impact |
|---|---|---|---|---|
| **P0** | **`llms.txt` racine (< 50 lignes)** + ressource MCP `motion://llms.txt` | `givemotion` | `llms.txt` + `apps/mcp-server/src/index.ts` | Découverte instantanée du moteur par n'importe quel agent IA. |
| **P0** | **Écosystème de skills modulaires `skills/mde/`** | `hyperframes`, `MotionCraft` | `skills/mde/SKILL.md` + `references/` + 5 sous-skills (`composition`, `animation`, `vector-design`, `storytelling`, `quality-control`) | Routage progressif sans saturer le contexte LLM. |
| **P0** | **Planche-contact (`contact-sheet`)** | `motionforge`, `ft-motion` | `scripts/contact-sheet.mjs` + outil MCP `build_contact_sheet` | Inspection visuelle en une seule image avant rendu 1080p. |
| **P0** | **Alignement automatique de fin audio (`apad` + `-t`)** | Audit interne MDE (`v5`/`v6`) | `scripts/render-artistique.mjs` (branche concat finale non-beat) | Élimine la dérive audio/vidéo résiduelle sur les exports longs. |
| **P1** | **Primitives physiques & perceptuelles** | `genmotion`, `ft-motion` | `packages/artistique/src/physics.ts` (`solveSpring`, `mixOklabHex`, `seededNoise`) | Transitions de couleur perceptuelles (OKLab), ressorts exacts, bruit 100 % déterministe. |
| **P1** | **Alerte `TEXT_DENSITY_HIGH` (> 4.5 mots/s)** | `motionforge` (`textcheck.mjs`) | `packages/artistique/src/validate.ts` (warning non bloquant) | Protège la lisibilité et le rythme sans bloquer les cas éditoriaux spéciaux. |
