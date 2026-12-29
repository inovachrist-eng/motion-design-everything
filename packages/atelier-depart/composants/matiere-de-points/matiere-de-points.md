---
nom: Matière de points
type: composant
resume: Des centaines de grains qui forment une quantité, puis se regroupent : montre un nombre sans graphique plat
nom-en: Matter made of dots
resume-en: Hundreds of grains that form a quantity, then gather in groups: shows a number without a flat chart
mots: [quantite, chiffre, donnees, particules, proportion, statistique, quantity, number, data, particles, statistic, dots]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

Each dot is worth something. `parts` sorts them into groups: the eye compares masses, not bars.

```json
{ "use": "matiere-de-points", "props": { "total": 400, "regroupe": 1.6, "parts": [{ "part": 0.7, "couleur": "#ff6a3d" }, { "part": 0.3, "couleur": "#4b5563" }] } }
```

Say on screen what a dot is worth. Replaces a histogram when the number counts more than the gap: [[montrer-plutot-que-lister]].
