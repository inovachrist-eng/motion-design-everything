---
nom: Avant, après
type: composant
resume: Deux images du même cadre, ou deux scènes, séparées par une limite de lumière qui passe de l'une à l'autre
mots: [avant, apres, comparaison, difference, resultat, changement, transformation, versus, evolution]
etat: essai
version: 1
besoin: [rythme, polices]
conditions: le même cadrage des deux côtés ; sinon l'œil cherche au lieu de comparer
origine: Motion Studio
---

```json
{ "use": "avant-apres", "props": { "avant": "$assets.a", "apres": "$assets.b", "passages": [{ "a": 0.8, "vers": 0.5 }, { "a": 3, "vers": 1 }] } }
```

- S'arrêter au milieu le temps de comparer, puis finir.
- Chaque côté peut être un élément : `{ "use": "code-qui-s-ecrit", "props": { … } }`, voir [[code-qui-s-ecrit]].
