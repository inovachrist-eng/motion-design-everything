# Motion Studio (MDE)

Logiciel libre qui fait des vidéos avec une IA : un programme Rust, un portail, un serveur MCP, un moteur de rendu et un moteur 3D.
Ce fichier donne le contexte de départ. Les règles par dossier sont dans `.claude/rules/` et se chargent quand on touche à ces fichiers.

## Où regarder

| Sujet | Dossier | Notes |
| --- | --- | --- |
| Programme, icône près de l'horloge, serveur local | `crates/ms-runtime`, `crates/ms-api` | `docs/ARCHITECTURE.md` |
| Films, file de rendu, atelier | `crates/ms-films` | `docs/architecture/vision.md` |
| Moteur 3D | `crates/ms-scene` | `docs/architecture/moteur-3d.md` |
| Rendu d'un film | `scripts/render-artistique.mjs`, `packages/artistique` | `docs/architecture/moteur-3d.md`, dernière partie |
| Portail actuel | `portail/` | `docs/architecture/portail-rust.md` pour son passage en Rust |
| Serveur MCP | `apps/mcp-server` | `docs/MCP_SPECIFICATION.md` |
| Demandes de la personne, faites ou non | | `docs/architecture/plan-et-verite.md` |

Faire un film : skill `mde`. Travailler sur le logiciel : skill `logiciel-motion-studio`.

## Règles qui valent partout

- Répondre en français, court et simple. Finir par ce qui est fait, pas fait, ou fait autrement.
- Dire avant de s'écarter d'une demande, jamais après.
- Le PC de travail est petit : 2 cœurs, 8 Go. Une seule tâche lourde à la fois : pas de compilation pendant un rendu.
- Une vitesse ou une mémoire s'annonce mesurée. Sinon, écrire « estimation ».
- Aucune accélération ne coûte de la qualité. Comparer les images côte à côte avant de garder.
- Un programme d'essai se lance toujours avec `--data-dir` vers un dossier à part. Sinon il ouvre la vraie base.
- Ne jamais chercher sur le disque entier. Ne rien modifier dans la copie figée du benchmark.
- Pas de commit ni d'envoi sans demande.

## Vérifier

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run docs:check
```

Le reste est dans `CONTRIBUTING.md`. Un contrat d'API, une table, un outil MCP ou un skill change : `docs/doc-map.json` dit quelle page suit.
