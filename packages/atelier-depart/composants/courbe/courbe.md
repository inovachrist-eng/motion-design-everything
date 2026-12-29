---
nom: Courbe
type: composant
resume: De vrais chiffres dans le temps, une ligne qui avance et le nombre qui change au bout, avec un seul repère expliqué
nom-en: Curve
resume-en: Real numbers over time, a line that moves forward and the number that changes at its end, with a single marker explained
mots: [courbe, chiffres, donnees, graphique, evolution, croissance, ventes, temps, statistique, resultat, progression, curve, numbers, data, chart, growth, sales, time, statistic, result]
etat: essai
version: 1
besoin: [rythme, polices]
conditions: des chiffres vrais, avec leur source ; quatre points au moins pour raconter une évolution
conditions-en: true numbers, with their source; four points at least to tell an evolution
limites: une seule ligne ; pour une part, [[part-allumee]] ; pour un nombre seul, [[grand-chiffre]]
limites-en: a single line; use [[part-allumee]] for a share, and [[grand-chiffre]] for a number alone
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#17120f" } },
  { "use": "courbe", "props": { "points": [{ "nom": "lundi", "valeur": 12 }, { "nom": "mardi", "valeur": 18 }, { "nom": "mercredi", "valeur": 15 }, { "nom": "jeudi", "valeur": 41 }], "unite": "%", "repere": { "nom": "mardi", "texte": "premier essai" } } }
] }
```

- The line starts from zero. A cut axis enlarges a small gap: say so if you do it.
- The line ends when the voice gives the result: `debut` and `duree` are set on it.
