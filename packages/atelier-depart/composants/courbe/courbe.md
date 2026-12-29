---
nom: Courbe
type: composant
resume: De vrais chiffres dans le temps, une ligne qui avance et le nombre qui change au bout, avec un seul repère expliqué
mots: [courbe, chiffres, donnees, graphique, evolution, croissance, ventes, temps, statistique, resultat, progression]
etat: essai
version: 1
besoin: [rythme, polices]
conditions: des chiffres vrais, avec leur source ; quatre points au moins pour raconter une évolution
limites: une seule ligne ; pour une part, [[part-allumee]] ; pour un nombre seul, [[grand-chiffre]]
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#17120f" } },
  { "use": "courbe", "props": { "points": [{ "nom": "lundi", "valeur": 12 }, { "nom": "mardi", "valeur": 18 }, { "nom": "mercredi", "valeur": 15 }, { "nom": "jeudi", "valeur": 41 }], "unite": "%", "repere": { "nom": "mardi", "texte": "premier essai" } } }
] }
```

- La ligne part de zéro. Un axe coupé grossit un petit écart : dis-le si tu le fais.
- Le tracé finit quand la voix donne le résultat : `debut` et `duree` se règlent sur elle.
