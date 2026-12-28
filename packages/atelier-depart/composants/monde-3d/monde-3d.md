---
nom: Monde 3D
type: composant
resume: Un lieu en vraie 3D filmé par une caméra, en une ligne de JSON : désert, temple, pyramides, statue, ville, montagnes, mer ou studio de produit, à l'aube, le jour, le soir ou la nuit
mots: [3d, camera, decor, lieu, paysage, ville, desert, montagne, mer, temple, pyramide, statue, studio, produit, nuit, soir, cinema]
etat: essai
version: 1
conditions: situer un lieu sans photo, ou poser un produit sur un socle ; cinq à huit secondes
limites: lieux inventés, jamais présentés comme un vrai endroit ; 60 à 370 ms par image sur un petit PC
preuve: huit lieux dessinés et regardés au banc d'essai le 28 décembre 2026, de 8 à 51 % plus rapides que la première version
origine: Motion Studio
---

Pour un lieu en 3D, prends d'abord `scene-3d` (page `mde/scene-3d` de la méthode) : même réglages, trois fois plus rapide, plus riche. `monde-3d` reste pour une machine où le moteur 3D ne démarre pas, ou pour un lieu dans un coin de l'image.

Choisis un lieu, une heure, un mouvement. Rien d'autre à écrire.

```json
{ "use": "monde-3d", "props": { "lieu": "ville", "moment": "nuit", "camera": "avance" } }
```

Avec des mots par-dessus, en couches :

```json
"layers": [
  { "use": "monde-3d", "props": { "lieu": "montagnes", "moment": "aube", "camera": "monte" } },
  { "use": "mots-portes-par-la-voix", "place": "bas", "props": { "phrase": "Tout commence ici" } }
]
```

Un produit, une application ou une photo sur son socle :

```json
{ "use": "monde-3d", "props": { "lieu": "studio", "moment": "jour", "camera": "tourne", "image": "$assets.capture", "couleur": "#2f6f5e" } }
```

## Ce qui rend bien

- Une seule scène 3D sur trois ou quatre : la 3D situe, une photo ou un visage raconte. Voir [[de-vraies-images]].
- Change le mouvement d'une scène à l'autre : `avance` entre dans une histoire, `monte` révèle, `longe` accompagne, `recule` conclut.
- `soir` et `aube` donnent les plus belles ombres. `nuit` allume les fenêtres de la ville et la lampe du temple.
- Cinq à huit secondes par scène. Le texte se pose bien avec [[mots-portes-par-la-voix]].
- Pour écrire sa propre matière, `peinture.tsx` peint une image entière avec un shader : voir [[photo-eclairee]] et [[signes-graves]].

## Limites

- Pour un décor presque fixe, une photo dans [[plans-en-profondeur]] va dix fois plus vite.
- Les lieux sont inventés. Pour un vrai endroit, montre une vraie photo.
