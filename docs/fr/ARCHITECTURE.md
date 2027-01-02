# Architecture — Synthèse Française (MDE)

[← Documentation FR](README.md) · [Architecture complète (EN)](../en/ARCHITECTURE.md)

MDE combine une application desktop Rust (`egui`/`wgpu`), un moteur 2D/audio/3D pur Rust, un compilateur de langage (`ms-mde-lang`), et des paquets TypeScript pour l'interopérabilité MCP et les composants Atelier.

```text
Utilisateur ──► Fenêtre Rust (ms-app) ──┐
                                         ├──► Runtime local (127.0.0.1:4789) ──► File de rendu ──► MP4
IA externe  ──► Serveur MCP (TS)     ───┘
                      │
                      └── film.mdsl ──► ms-mde-lang ──► ms-2d / ms-scene / ms-audio
```

## Références détaillées
- **Langage `film.mdsl`** : [Du JSON au langage MDE](architecture/mde-dsl.md) · [La suite](architecture/mde-dsl-suite.md)
- **Portage validation Artistique** : [Artistique en Rust](architecture/artistique-rust.md)
- **Moteur 3D / Portail Rust / Mises à jour signées** : [`docs/en/architecture/`](../en/README.md#architecture-notes)
- **Performance Build & CI/CD** : [Audit comparatif Cargo vs Bazel](AUDIT_BUILD_CI.md)
- **Organisation du dépôt** : [organisation.md](architecture/organisation.md)
