---
nom: Ruban tissé
type: composant
resume: Un ruban lisse en vraie 3D s'enroule autour d'un mot épais, devant puis derrière, avec ombres de contact et caméra
nom-en: Woven ribbon
resume-en: A smooth ribbon in real 3D wraps around a thick word, in front then behind, with contact shadows and a camera
mots: [3d, profondeur, relief, ruban, tube, tisser, volume, lisse, showreel, titre, depth, ribbon, weave, smooth, title]
etat: essai
version: 1
besoin: [rythme, dessin, gestes, polices, relief]
conditions: Montrer la profondeur, un lien, un parcours ; un titre fort de 2 à 5 secondes
conditions-en: Showing depth, a link, a path; a strong title of 2 to 5 seconds
limites: Trois à sept lettres : au-delà, le mot devient petit. Le ruban cache toujours une partie des lettres : laisse le mot seul un instant avant
limites-en: Three to seven letters: beyond that, the word becomes small. The ribbon always hides part of the letters: leave the word alone for a moment before
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
preuve-en: Seen in the showreel v02, 1080p at 60 pictures per second, on 28 December 2026
origine: Motion Studio
---

The ribbon only changes side above and below the letters: it never goes through them. It is the rule to keep in any scene where two objects cross.

What makes the volume beautiful here, to reuse elsewhere: smooth normals and no facet, a single light, a soft reflection, a shadow where the objects touch, the same shadow carried onto the wall.

```json
{"use": "ruban-tisse", "props": {"mot": "DEPTH", "tisse": 2.1, "duree": 3.3, "elan": 0.55}}
```

See [[le-mot-est-l-acteur]].
