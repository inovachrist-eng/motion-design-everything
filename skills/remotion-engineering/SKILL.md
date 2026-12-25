---
name: remotion-engineering
description: Architecture Remotion, compositions déterministes, profils de rendu et cache par scène.
version: 0.1.0
---
# remotion-engineering
1. Toujours itérer avec `render_video(profile="draft")` (0.5x, CRF 28) avant `preview` ou `production`.
2. Utiliser `packages/video-engine` pour injecter les tokens BrandKit.
3. Ne jamais écraser un rendu précédent : chaque rendu crée une version immuable `v1`, `v2`…
