---
nom: Rythme
type: script
resume: Courbes de temps communes à tous les composants : arriver, voyager, respirer, décaler
mots: [courbe, temps, ease, ressort, animation]
etat: essai
version: 1
origine: Motion Studio
---

Toutes les fonctions prennent `t`, la seconde de la scène, et rendent un nombre : la même seconde donne toujours la même image.

- `arrive(t, debut, duree)` : de 0 à 1, vite puis doucement. Pour ce qui entre.
- `voyage(t, debut, duree)` : doux aux deux bouts. Pour ce qui se déplace.
- `ressort(t, debut)` : dépasse un peu puis se pose. À réserver à un seul objet par scène.
- `souffle(t, periode)` : va et vient entre -1 et 1. Pour qu'une image fixe reste vivante.

Voir [[un-seul-geste-fort]].
