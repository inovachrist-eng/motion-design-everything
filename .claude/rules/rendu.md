---
paths:
  - "scripts/render-artistique.mjs"
  - "scripts/bench-rendu.mjs"
  - "packages/artistique/**"
  - "packages/atelier-depart/**"
---
# Rendering films

- Normal path: the page is drawn in a canvas and its raw pixels go to FFmpeg. `--pictures photo` brings back the old path.
- Three photos per scene check the direct path. A difference puts the scene back to photos: do not widen the threshold to save time.
- The browser keeps about 12 MB per frame: cleaning up every 20 frames is mandatory.
- Measure with `scripts/bench-rendu.mjs`, with no other render in progress. Usual noise: 5 to 15%.
- The Node script weighs about 1% of the processor during a render: rewriting it speeds up almost nothing.
- Cone marching without neighbours: off by default, it makes dark squares on some monuments.
