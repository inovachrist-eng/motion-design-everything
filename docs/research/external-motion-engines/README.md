# Recherche externe & Évolution architecturale — MDE

Ce dossier regroupe l'audit factuel de dépôts externes spécialisés en **motion design programmable**, **rendu déterministe**, **skills IA** et **génération vidéo**, ainsi que les décisions architecturales et le plan d'évolution appliqué à **Motion Design Everything (MDE)**.

> **Principe d'honnêteté** : aucune métrique, URL ou fonctionnalité non vérifiée n'est inventée. Les dépôts introuvables (`anthropics/motion-anything` → HTTP 404, redirigé vers `nexu-io/motion-anything`), les coquilles (`zoetrope/zoetrope` → README uniquement) et les homonymes sans URL unique sont explicitement signalés dans [unverified-and-stubs.md](repositories/unverified-and-stubs.md).

## Navigation

### 1. Fiches d'analyse des dépôts (15 sections)
- [MotionForge (`aykutucesai/motionforge`)](repositories/motionforge.md)
- [Genmotion (`Afnanksalal/genmotion`)](repositories/genmotion.md)
- [givemotion (`givemotion/givemotion`)](repositories/givemotion.md)
- [Motion Anything (`nexu-io/motion-anything`)](repositories/motion-anything.md)
- [Lumina (`lumina-rs/lumina`)](repositories/lumina.md)
- [ft-motion (`imserhatdemir/ft-motion`)](repositories/ft-motion.md)
- [MotionCraft (`ahmdd4vd/MotionCraft`)](repositories/motioncraft.md)
- [Motion Lab (`berlinify/motion-lab`)](repositories/motion-lab.md)
- [HyperFrames (`heygen-com/hyperframes`)](repositories/hyperframes.md)
- [Marketing Videos (`sub-level/marketing-videos`)](repositories/marketing-videos.md)
- [Coquilles & dépôts non vérifiés (`zoetrope`, `MotionKit`, `MotionEditor`, `Motion Studio`, `MotionScript`)](repositories/unverified-and-stubs.md)

### 2. Comparatifs
- [Matrice des fonctionnalités](comparisons/feature-matrix.md)
- [Comparaison architecturale](comparisons/architecture-comparison.md)
- [Comparaison technologique](comparisons/technology-comparison.md)

### 3. Opportunités & Décisions
- [Fonctionnalités à adopter](opportunities/features-to-adopt.md)
- [Fonctionnalités à éviter](opportunities/features-to-avoid.md)
- [Opportunités d'innovation](opportunities/innovation-opportunities.md)

### 4. Architecture & ADR
- [Audit de l'architecture MDE actuelle](architecture/current-architecture-audit.md)
- [Architecture cible proposée](architecture/proposed-architecture.md)
- [ADR-001 : Creative IR incrémental plutôt que réécriture monolithique](architecture/adr/ADR-001-incremental-creative-ir-over-monolithic-rewrite.md)
- [ADR-002 : Skills modulaires `skills/mde/` et `llms.txt`](architecture/adr/ADR-002-modular-skills-and-llms-txt.md)

### 5. Roadmap
- [Plan d'implémentation](roadmap/implementation-plan.md)
- [Correctifs ciblés](roadmap/bug-fixes.md)
- [Performance](roadmap/performance.md)
- [Suivi d'avancement](roadmap/progress.md)
