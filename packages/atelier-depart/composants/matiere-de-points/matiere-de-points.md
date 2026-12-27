---
nom: Matière de points
type: composant
resume: Des centaines de grains qui forment une quantité, puis se regroupent : montre un nombre sans graphique plat
mots: [quantite, chiffre, donnees, particules, proportion, statistique]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

Chaque point vaut quelque chose. `parts` les range en groupes : l'œil compare des masses, pas des barres.

```json
{ "use": "matiere-de-points", "props": { "total": 400, "regroupe": 1.6, "parts": [{ "part": 0.7, "couleur": "#ff6a3d" }, { "part": 0.3, "couleur": "#4b5563" }] } }
```

Dire à l'écran ce que vaut un point. Remplace un histogramme quand le nombre compte plus que l'écart : [[montrer-plutot-que-lister]].
