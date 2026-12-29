---
nom: Avant, après
type: composant
resume: Deux images du même cadre, ou deux scènes, séparées par une limite de lumière qui passe de l'une à l'autre
nom-en: Before, after
resume-en: Two pictures of the same frame, or two scenes, separated by an edge of light that moves from one to the other
mots: [avant, apres, comparaison, difference, resultat, changement, transformation, versus, evolution, before, after, comparison, result, change]
etat: essai
version: 1
besoin: [rythme, polices]
conditions: le même cadrage des deux côtés ; sinon l'œil cherche au lieu de comparer
conditions-en: the same framing on both sides; otherwise the eye searches instead of comparing
origine: Motion Studio
---

```json
{ "use": "avant-apres", "props": { "avant": "$assets.a", "apres": "$assets.b", "passages": [{ "a": 0.8, "vers": 0.5 }, { "a": 3, "vers": 1 }] } }
```

- Stop in the middle long enough to compare, then finish.
- Each side can be an element: `{ "use": "code-qui-s-ecrit", "props": { … } }`, see [[code-qui-s-ecrit]].
