---
paths:
  - "crates/**"
---
# Rust code

- `ms-films` carries the logic. An interface calls it, it does not copy it.
- The port first, the database next: a second copy of the program must touch nothing.
- "Quitter" (Quit) stops the program cleanly. Closing a window never stops a render.
- `ms-scene`: keep the 4x smoothing. The trial with one point per pixel damaged the edges and was removed.
- A shader change is proven by compared pictures, not by the compilation.
