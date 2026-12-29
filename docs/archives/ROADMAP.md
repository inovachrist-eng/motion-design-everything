# Roadmap: Motion Studio

| Phase | Name | Key goal | Validation criterion |
|---|---|---|---|
| **0** | Complete audit | State of the repository, toolchain, `vision-frontend`, choice of Option A | Finished & validated |
| **1–2** | Design & Planning | `docs/` specifications, living checklist, Monorepo structure, 1st commit | Rust + Dashboard builds green, push `origin/main` |
| **3** | Technical Foundation | `MotionStudio.exe` (Tray + Axum + SQLite) + Workspaces/Projects CRUD | Startup < 500 ms, SQLite persistence, clean stop |
| **4** | Video Engine | Node.js Worker + Remotion + GSAP/Three.js/Lottie/Tailwind + FFmpeg cache | 2 distinct MP4 files in 2 independent projects |
| **5** | Component Intelligence | External scanner, AST, similarity scoring, generator + adapters, Registry | 1 component reused between 2 heterogeneous projects |
| **6** | MCP & Skills | Compact MCP server + 12 progressive Skills + permissions | End-to-end video production by an AI agent |
| **7** | Advanced Observability | Complete Windows collection, V1/V2 comparator, recommendations | Detection of a measurable regression + recommendation |
| **8** | Complete Dashboard | 15 screens (Blue/Green/Black Design System, WCAG 2.2 AA) | Adapted `vision-frontend` audit ≥ 90/100 |
| **9** | Quality & Release | Complete GitHub Actions CI, doc drift, Windows release build | Green CI + release `v0.1.0` tagged |
