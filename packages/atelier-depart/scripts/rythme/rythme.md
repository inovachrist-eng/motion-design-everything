---
nom: Rythme
type: script
resume: Courbes de temps communes à tous les composants : arriver, voyager, respirer, décaler
nom-en: Rhythm
resume-en: Time curves shared by all the components: arrive, travel, breathe, stagger
mots: [courbe, temps, ease, ressort, animation, curve, time, spring, timing]
etat: essai
version: 1
origine: Motion Studio
---

All the functions take `t`, the second of the scene, and return a number: the same second always gives the same picture.

- `arrive(t, debut, duree)`: from 0 to 1, fast then gently. For what enters.
- `voyage(t, debut, duree)`: gentle at both ends. For what moves across.
- `ressort(t, debut)`: overshoots a little then settles. To be kept for a single object per scene.
- `souffle(t, periode)`: back and forth between -1 and 1. So that a still picture stays alive.

See [[un-seul-geste-fort]].
