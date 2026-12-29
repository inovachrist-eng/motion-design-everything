# External research & Architectural evolution: MDE

This folder gathers the factual audit of external repositories specialised in **programmable motion design**, **deterministic rendering**, **AI skills** and **video generation**, together with the architectural decisions and the evolution plan applied to **Motion Design Everything (MDE)**.

> **Honesty principle**: no unverified metric, URL or feature is invented. The repositories that cannot be found (`anthropics/motion-anything` → HTTP 404, redirected to `nexu-io/motion-anything`), the shells (`zoetrope/zoetrope` → README only) and the homonyms without a unique URL are explicitly reported in [unverified-and-stubs.md](repositories/unverified-and-stubs.md).

## Navigation

### 1. Repository analysis sheets (15 sections)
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
- [Shells & unverified repositories (`zoetrope`, `MotionKit`, `MotionEditor`, `Motion Studio`, `MotionScript`)](repositories/unverified-and-stubs.md)

### 2. Comparisons
- [Feature matrix](comparisons/feature-matrix.md)
- [Architectural comparison](comparisons/architecture-comparison.md)
- [Technology comparison](comparisons/technology-comparison.md)

### 3. Opportunities & Decisions
- [Features to adopt](opportunities/features-to-adopt.md)
- [Features to avoid](opportunities/features-to-avoid.md)
- [Innovation opportunities](opportunities/innovation-opportunities.md)

### 4. Architecture & ADR
- [Audit of the current MDE architecture](architecture/current-architecture-audit.md)
- [Proposed target architecture](architecture/proposed-architecture.md)
- [ADR-001: Incremental Creative IR rather than a monolithic rewrite](architecture/adr/ADR-001-incremental-creative-ir-over-monolithic-rewrite.md)
- [ADR-002: Modular skills `skills/mde/` and `llms.txt`](architecture/adr/ADR-002-modular-skills-and-llms-txt.md)

### 5. Roadmap
- [Implementation plan](roadmap/implementation-plan.md)
- [Targeted fixes](roadmap/bug-fixes.md)
- [Performance](roadmap/performance.md)
- [Progress tracking](roadmap/progress.md)
