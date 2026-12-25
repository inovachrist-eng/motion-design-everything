# Roadmap — Motion Studio

| Phase | Nom | Objectif clé | Critère de validation |
|---|---|---|---|
| **0** | Audit complet | État des lieux dépôt, toolchain, `vision-frontend`, choix Option A | Terminé & validé |
| **1–2** | Conception & Planification | Spécifications `docs/`, checklist vivante, structure Monorepo, 1er commit | Builds Rust + Dashboard verts, push `origin/main` |
| **3** | Socle Technique | `MotionStudio.exe` (Tray + Axum + SQLite) + Workspaces/Projects CRUD | Démarrage < 500 ms, persistance SQLite, arrêt propre |
| **4** | Moteur Vidéo | Worker Node.js + Remotion + GSAP/Three.js/Lottie/Tailwind + cache FFmpeg | 2 MP4 distincts dans 2 projets indépendants |
| **5** | Component Intelligence | Scanner externe, AST, scoring similarité, générateur + adaptateurs, Registry | 1 composant réutilisé entre 2 projets hétérogènes |
| **6** | MCP & Skills | Serveur MCP compact + 12 Skills progressifs + permissions | Production vidéo de bout en bout par un agent IA |
| **7** | Observabilité Avancée | Collecte Windows complète, comparateur V1/V2, recommandations | Détection d'une régression mesurable + recommandation |
| **8** | Dashboard Complet | 15 écrans (Design System Bleu/Vert/Noir, WCAG 2.2 AA) | Audit `vision-frontend` adapté ≥ 90/100 |
| **9** | Qualité & Release | CI GitHub Actions complète, dérive doc, build Windows release | CI verte + release `v0.1.0` taguée |
