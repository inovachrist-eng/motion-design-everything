---
nom: Ruban tissé
type: composant
resume: Un ruban lisse en vraie 3D s'enroule autour d'un mot épais, devant puis derrière, avec ombres de contact et caméra
mots: [3d, profondeur, relief, ruban, tube, tisser, volume, lisse, showreel, titre]
etat: essai
version: 1
besoin: [rythme, dessin, gestes, polices, relief]
conditions: Montrer la profondeur, un lien, un parcours ; un titre fort de 2 à 5 secondes
limites: Trois à sept lettres : au-delà, le mot devient petit. Le ruban cache toujours une partie des lettres : laisse le mot seul un instant avant
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
origine: Motion Studio
---

Le ruban ne change de côté qu'au-dessus et au-dessous des lettres : il ne les traverse jamais. C'est la règle à garder dans toute scène où deux objets se croisent.

Ce qui rend le volume beau ici, à reprendre ailleurs : des normales lisses et aucune facette, une seule lumière, un reflet doux, une ombre là où les objets se touchent, la même ombre reportée sur le mur.

```json
{"use": "ruban-tisse", "props": {"mot": "DEPTH", "tisse": 2.1, "duree": 3.3, "elan": 0.55}}
```

Voir [[le-mot-est-l-acteur]].
