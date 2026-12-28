# MDE : une couche d'optimisation du rendu WebGL (note de passation du film NEXORA)

Demande de l'utilisateur, pendant le film : le moteur devrait d'abord être une interface d'optimisation mathématique et logicielle qui accélère le rendu d'une scène, plutôt qu'un espace 3D de plus, et rester complémentaire d'autres MCP de modélisation. Contenus courts : 1 min 30 au maximum.

Rien n'a été changé dans le moteur. Le moteur lui-même n'a pas été lu : ce qui suit vient du film, de la méthode et des réponses des outils.

## Ce que le film a dû écrire lui-même

Code : `D:\CODAGE\mde-essais\A-B02\projets\nexora-technology-refined\nexora\`

| Besoin | Où | État |
| --- | --- | --- |
| Cibles HDR (RGBA16F), plusieurs passes | `nexora.tsx`, `cible`, `moteur` | réutilisable presque tel quel |
| Halo sur 7 niveaux, courbe de film, grain, vignette | `ombres.ts`, `BAISSE`, `MONTE`, `FINITION` | réutilisable tel quel |
| Lissage et flou de mouvement par accumulation | `nexora.tsx`, boucle `nb` | à rendre général |
| Milliers de traits et de points en un appel, avec flou de profondeur | `ombres.ts`, `TRAIT_S`, `TRAIT_F` | réutilisable tel quel |
| Profondeur partagée entre l'objet et les traits | canal alpha de `m.app` | à rendre général |
| Appareil par rayons, lumière de studio | `ombres.ts`, `APPAREIL`, `STUDIO` | propre au film, sauf `STUDIO` |

`atelier/relief` donne la toile, les programmes et la caméra, mais ni HDR, ni passes, ni accumulation.

## Ce que la couche ferait

1. **Recevoir** : un `.glb` d'un MCP de modélisation (Blender ou autre). `scene-3d` l'accepte déjà d'après sa documentation ; non essayé ici.
2. **Préparer une fois** : ce qui ne change pas (bruit, relief, ombres fixes) est calculé avant, et gardé.
3. **Budgéter** : échantillons choisis par plan, d'après le mouvement et le flou. NEXORA le fait à la main : 1 pour le mot, 6 pour l'appareil, 10 quand la caméra tourne, 18 en gros plan.
4. **Séparer les cadences** : les traits coûtent peu et sont dessinés jusqu'à 4 fois plus souvent que l'objet.
5. **Sauter le vide** : boîte englobante, puis petite passe de distance (leçon `shader-rapide-et-propre`).
6. **Mesurer** : temps par image et ressemblance, avant de garder un réglage.

## Ordre proposé

1. Sortir du film un élément d'atelier `scene-hdr` : cibles, accumulation, traits, halo, finition.
2. Lui faire dessiner un maillage `.glb` avec `STUDIO`.
3. Ajouter le budget automatique, puis le comparer au réglage à la main de NEXORA.

Fini quand : une scène courte avec un `.glb` se règle depuis `film.json`, sans code, et que le gain de temps est mesuré sur ce PC (HD Graphics 620, 8 Go).
