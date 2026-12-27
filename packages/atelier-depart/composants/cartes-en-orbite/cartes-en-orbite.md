---
nom: Cartes en orbite
type: composant
resume: Des photos ou objets qui tournent lentement en 3D autour d’un centre, celle dont on parle venant devant
mots: [3d, carrousel, galerie, orbite, photos, comparer]
etat: essai
version: 1
besoin: [rythme]
origine: Motion Studio
---

La carte `devant` vient face à la caméra au moment dit ; les autres restent visibles autour.

```tsx
<CartesEnOrbite t={t} cartes={[<Photo src={MDE.media.a} />, …]} etapes={[{ a: 0, devant: 0 }, { a: 3.2, devant: 2 }]} />
```

De trois à sept cartes. Se marie avec [[plans-en-profondeur]] posé derrière, en flou.
