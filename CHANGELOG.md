# Changelog

All notable changes to **Motion Studio** are documented in this file.

## [Unreleased]

### Added: the 3D engine draws more than places
- **Points, strokes and veils of light**, up to hundreds of thousands, that change shape: `scene-hdr` and `nuees` in `film.json`.
- **Metal, glass and lamp reflections**, glow, motion blur, fine edges, and your own WGSL function for a shape.
- **The MCP sound tool** and atelier search by technique.
- **Very short shots**: a shot without voice under 1.5 s gives a warning, no longer a refusal, and keeps its exact duration.
- **"Le point sur les i"**, a one-minute video at the top of the README, which shows what MDE can do.

### Fixed: videos inside a scene
- The final render stopped because it could not read the frames of the video.
- The first frame was white.
- One frame out of three was shown twice, and the next one skipped.
- The MCP refused to write a `.wgsl` file.

### Added
- **Portal** rebuilt and included in the executable: Home, Films, Renders, Voices, Library, AI connection, Settings, in light and dark.
- **Workspace**: one project = one folder, chosen in the Settings or with the MCP tool `workspace`. Temporary files go in the system's data folder.
- **Render queue** that persists, shared by the portal and the MCP: pause, stop, resume after a restart.
- **Package to download** for Windows and Linux, tried by GitHub Actions.
- **A single pipeline**, from the checks to the tried package, and a separate **release**, automatic or manual, whose version comes from the commits.
- **Licence notices** for the program's libraries and fonts, written into the package and checked.

### Added: 3D and know-how
- **Our own 3D engine**, in Rust: `scene-3d` in `film.json` gives a place, a time of day, a camera and objects. From 387 to 40 ms per frame on the desert, from 109 to 35 ms on the temple, on a small PC.
- **`mde` skill**: seven new pages (animation, drawing, sound, volume, recipes, defects, 3D scene), and the story, direction and critique pages completed.
- **"How it works" guide** redone: getting started, who does what, the skills, 3D, common questions.
- **Example** `examples/le-chemin-de-l-eau`: a short 3D film, to open and copy.

### Changed
- The fade between two scenes is smooth, without grain. An old film rendered again will have these fades.

### Added: the atelier
- **Atelier**: a linked memory, shared by all the films. Components, sounds, styles, lessons and templates are kept there with their instructions, their links, their versions and their history. What is used stays in front, the rest fades without being deleted.
- **Six MCP tools** (`atelier_*`) and thirteen first items supplied.
- **Scenes in React**: `customHtmlRef` accepts a `.tsx` file.
- **Atelier page** of the portal: the network, the entries, the search.

### Fixed
- The progress bar at the bottom of the picture was shown without being asked for. It is hidden, except with `hideFooter: false`.
- An address such as `localhost.evil.com` passed the API's origin check.
- A failed drawing gave a coloured card without warning; it is now an error.

### Removed
- `apps/dashboard`, replaced by the portal.

## [0.1.0] - 2026-12-25

### Added
- **Rust Windows runtime (`MotionStudio.exe`)**: light daemon with no console in release, Windows System Tray, local Axum API (`127.0.0.1:4789`), real-time WebSocket, `Origin` anti-CSRF guard, `x-request-id` and structured JSON errors.
- **SQLite persistence (SQLx + WAL)**: Workspaces, Projects, BrandKits, Assets, Videos, Scenes, immutable Versions, Jobs, immutable Renders, SharedComponents, ComponentAdapters and OptimizationRecommendations.
- **Hybrid Video Engine**: `ms-worker-host` (cache by SHA-256 hash of the scene, FFmpeg `-c copy` concatenation, clean cancellation) + `packages/video-engine` (BrandKit, GSAP bridge) + `packages/scene-library` (4 templates).
- **Component Intelligence**: `ms-analyzer` (external scan, SHA-256 fingerprint, CSS/Tailwind token extraction, multi-criteria scoring 0–100) + `packages/component-registry`.
- **MCP Server & 12 AI Skills**: `apps/mcp-server` (17 compact tools validated with Zod, pagination, Resources, Prompts) and 12 progressive Skills in `skills/`.
- **Advanced Observability**: ring buffer of Windows metrics, render comparator V(n-1) vs V(n), automatic detection of regressions and recommendations with figures.
- **Web Dashboard (Blue / Green / Black)**: React 19 + Vite 8 + Tailwind v4 interface polished with `impeccable` (Studio & Projects, Components, Monitoring, AI Agents & MCP).
- **DevOps & CI/CD**: `start-dev.ps1`, GitHub Actions CI (`verify_rust`, `verify_dashboard`, `verify_mcp`, `smoke_runtime_windows`), `Docs Drift Check` and `Release Windows`.
