# Lumière, points et traits, sans écrire de shader

`scene-hdr` est le moteur 3D de Motion Studio parti du noir : halo, flou de mouvement et flou d'objectif sont déjà là. **N'écris pas ton propre moteur WebGL** : il coûte des milliers de tokens et se dessine plus lentement. Quand il te manque une forme, écris-la seule, avec `code`.

```json
{ "id": "naissance", "durationSec": 6, "narrationMode": "silent", "layers": [
  { "use": "scene-hdr", "props": {
    "fond": ["#06222c", "#010406"],
    "trajet": [{ "a": 0, "position": [0, 0.4, 5], "regard": [0, 0, 0] }, { "a": 6, "position": [1.5, 0, 3.2], "regard": [0, 0, 0] }],
    "nettete": { "sur": [0, 0, 0], "flou": 0.5 },
    "nuees": [
      { "genre": "points", "forme": ["nuage", "meduse"], "nombre": 120000, "couleur": ["#7fe9e0", "#2fa6c8"], "eclat": 1.4, "souffle": 0.01,
        "cles": [{ "a": 1, "forme": "nuage" }, { "a": 3.5, "forme": "meduse" }, { "a": 5, "desordre": 0, "eclat": 1.4 }, { "a": 6, "desordre": 2.5, "eclat": 0, "elan": "lance" }] },
      { "genre": "traits", "forme": "flux", "nombre": 120, "couleur": ["#0aa6d8", "#d8fbff"], "eclat": 0.6, "grandeur": 2, "coule": 0.3, "trace": 0, "cles": [{ "a": 2, "trace": 1 }] }
    ] } },
  { "use": "./titre.tsx", "de": 4 } ] }
```

Seule dans le premier calque. Les mots se posent dans les calques suivants. Tous les réglages de [scene-3d.md](scene-3d.md) marchent aussi : `vue`, `trajet`, `camera`, `lumieres`, `objets` (boîtes, métal, modèles `.glb`), `brume`, `eclat` (le halo). Le lieu de départ s'appelle `vide`.

## Une nuée

| Réglage | Valeurs |
| --- | --- |
| `genre` | `points`, `traits` (chacun une ligne), `voile` (une surface), `plaque` (une pile de plaques de verre gravées) |
| `forme` | `sphere`, `anneau`, `helice`, `plan`, `vague`, `galaxie`, `tunnel`, `nuage`, `cube`, `meduse`, `flux`, `circuit`, `ruban`, `image`, `code`. Une liste, pour passer de l'une à l'autre avec `cles` |
| `image` | `$assets.logo` : les points se rangent sur ses parties claires (clair sur noir ou transparent). Un mot, une marque, une silhouette |
| `nombre`, `fil` | points (20 000, un million au plus), traits (400) et segments par trait (64), rangs du voile (97) |
| `taille` | en mètres : 0,004 à 0,02 |
| `couleur` | une, ou deux : du début à la fin du trait |
| `eclat` | 1 se lit bien quel que soit le nombre ; au-dessus de 1,5 le halo monte |
| `opaque` | 0 : lumière. 1 : matière, pour un voile éclairé par `lumieres` ou de l'encre sur un `fond` clair |
| `brillance` | pour un voile opaque : 0 mat, 1 métal, qui reflète chaque lampe comme une grande boîte de lumière |
| `position`, `tourne`, `toupie`, `grandeur` | une forme tient dans un rayon de 1 mètre environ |
| `desordre`, `souffle` | éparpillement en mètres ; dérive vivante |
| `trace` | part déjà dessinée, de 0 à 1 : la tête du trait est vive |
| `coule` | impulsions qui courent le long des traits, par seconde |
| `egal` | pour des traits : 1, tous de la même épaisseur et du même éclat. Un dessin technique ; sans lui, un fouillis vivant |
| `de`, `a` | secondes où elle est là |

`cles` : `[{ "a": 2, "eclat": 0 }, …]` avec `forme`, `eclat`, `taille`, `desordre`, `souffle`, `trace`, `grandeur`, `position`, `tourne`, et `elan` (`doux`, `droit`, `rebond`, `lance`). Un réglage part de sa valeur de départ et rejoint chaque clé où il est écrit. Écris une clé pour le tenir avant de le changer.

`flou_mouvement` vaut 0,5, comme au cinéma. Ce qui ne bouge pas ne coûte rien de plus.

## Une forme à toi

`"code": "./creature.wgsl"`, un fichier du projet, ou le texte directement. Une seule fonction donne la place de chaque point, trait ou surface :

```wgsl
fn forme(k: f32, s: f32, t: f32) -> vec3f { // k : lequel, de 0 à 1 ; s : où dessus, de 0 à 1 ; t : seconde de la scène
  let a = s * TOUR; let r = 1. + .2 * sin(a * 5. + t);
  return vec3f(cos(a) * r, (k - .5) * .4, sin(a) * r);
}
```

Prêts à servir dedans : `TOUR`, `S(a, b, x)` (passage doux), `n3(p)` (bruit), `hasard3(u32(k * 65536.), 1u)`. La même fonction sert aux trois genres : des points sur un `voile` presque transparent donnent un corps. Une faute est dite avant le rendu, avec sa ligne.

## Un plan technique, un fil de fer

- **Des plaques** : `{ "genre": "plaque", "nombre": 7, "motif": ["grille", "cercles", "rayons", "points"], "trou": [0.64, 0, 0.64, 0], "coin": 0.34, "ecart": 0.42, "opaque": 0.8, "couleur": ["#93b4cc", "#19c8ee"] }`. Motifs : `grille`, `cercles`, `rayons`, `points`, `uni` ; `motif` et `trou` se répètent d'une plaque à l'autre, quatre au plus. Elles s'empilent sur l'axe z, demi-côté d'un mètre. Dans `cles` : `ecart` les ouvre, `trace` les fait naître du centre, `balai` (de -2,4 à 3,6) y passe une bande de lumière.
- **Des traits qui se raccordent** : une forme en morceaux avec `code` et `"egal": 1`. Chaque morceau peut arriver d'ailleurs, puis prendre sa place.
- **La lumière de chaque trait, ou de chaque point** : à côté de `forme`, une seconde fonction, `fn eclaire(k: f32, s: f32, t: f32) -> vec2f`. Le premier nombre va de la première à la deuxième couleur, le second multiplie l'éclat. C'est ainsi qu'une vague de lumière parcourt une architecture. Un éclat de 0 cache le point : un nuage en désordre peut s'éteindre dans un objectif et ressortir en trame.
- Une longue focale (`focale` de 2,3, caméra à 9 ou 12 mètres) rend un dessin technique ; 1,6 de près le déforme. Traits de 0,0035, fond presque noir, une trame très pâle derrière.

## Un vrai objet : métal, verre, lumière de studio

Le lieu `vide` éclaire comme un studio photo : de grandes boîtes de lumière se reflètent dans les matières. `reflets` en règle la force (1 ; 0 l'éteint) et s'écrit aussi dans un autre lieu ; le sol `studio` les a déjà. `flou_mouvement` y vaut 0,5 : `0` pour des particules nettes au point près. Un appareil, un flacon, une montre se font en quelques lignes, sans modèle :

```json
{ "id": "produit", "durationSec": 4, "narrationMode": "silent", "layers": [
  { "use": "scene-hdr", "props": {
    "fond": ["#07090c", "#020304", "#141a20"], "sol": "poli", "nettete": { "sur": [0, 1.1, 0.2], "flou": 0.4 },
    "lumieres": [{ "position": [3.4, 2, 2.2], "couleur": "#4fd0ff", "force": 1.1 }],
    "trajet": [{ "a": 0, "position": [-1.9, 1.7, 4.2], "regard": [0, 1.1, 0] }, { "a": 4, "position": [-0.6, 1.4, 2.6], "regard": [0, 1.1, 0] }],
    "objets": [
      { "nom": "appareil", "position": [0, 1.1, 0], "tourne": [90, 0, 0], "pose": false },
      { "nom": "objectif", "suit": "appareil", "cles": [{ "a": 0, "position": [0, 0.9, 0] }, { "a": 2, "position": [0, 0, 0] }] },
      { "forme": "profil", "profil": [[0, -0.36], [0.9, -0.36], [1, -0.26], [1, 0.1], [0.94, 0.17], [0, 0.17]], "carre": 0.78, "arrondi": 0.035, "matiere": "graphite", "suit": "appareil" },
      { "forme": "profil", "profil": [[0.63, 0.1], [0.63, 0.3], [0.6, 0.33], [0.47, 0.3], [0.46, 0.18], [0, 0.18]], "arrondi": 0.008, "matiere": "brosse", "suit": "objectif" },
      { "forme": "profil", "profil": [[0.44, 0.22], [0.3, 0.3], [0.14, 0.34], [0, 0.35]], "arrondi": 0.05, "matiere": "verre", "suit": "objectif" }
    ],
    "nuees": [{ "genre": "points", "forme": "nuage", "nombre": 400, "taille": 0.012, "grandeur": 0.05, "position": [0, 0.22, 0], "couleur": "#8feaff", "eclat": 0.8, "suit": "objectif" }]
  } } ] }
```

- **`profil`** : une ligne `[rayon, hauteur]`, de bas en haut, tournée autour de l'axe vertical. `carre` de 0 (rond) à 1 (carré aux coins doux), `arrondi` adoucit les arêtes en mètres. Sans arête adoucie, rien ne brille.
- **Matières d'objet** : `graphite`, `chrome`, `brosse` (métal brossé en rond), `laque`, `verre`. `rugosite` de 0 (miroir) à 1 dans `{ "nom": "chrome", "rugosite": 0.3 }`. Une bande de `lampe` avec `lueur` dessine un contour lumineux.
- **`nom` et `suit`** : ce qui suit un objet bouge et tourne avec lui, nuées comprises. Un objet avec un `nom` et sans `forme` est un axe invisible : c'est lui qu'on tourne. Des pièces écartées qui se rejoignent avec `cles`, c'est une vue éclatée.
- Une troisième couleur dans `fond` est une lueur au milieu : l'objet sombre s'en détache.
- Un détail tous les quelques centimètres (gorge, bague, graduation en `traits`, logo gravé en `photo`) fait croire à l'objet. Une seule couleur de lumière.

## Que ce soit beau

- Un sujet, et de la vraie profondeur : quelques points gros et flous tout près de la caméra, une poussière au loin.
- Deux couleurs au plus, plus une chaude pour ce qu'il faut regarder.
- Laisse du noir. Si tout brille, plus rien ne brille : un `eclat` de 0,4 à 1 pour ce qui entoure, plus de 1,5 pour une seule chose. Une couleur vive et trop d'éclat donnent du blanc.
- Des traits serrés deviennent une tache : 200 à 500 se lisent, 1 500 non.
- La caméra avance pendant que la forme change : c'est ce qui donne le poids.
