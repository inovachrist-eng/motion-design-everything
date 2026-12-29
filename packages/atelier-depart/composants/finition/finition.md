---
nom: Finition
type: composant
resume: Le dernier calque de chaque scène : bords, grain, bandes et repère, pour que tout le film ait le même regard
mots: [finition, grain, vignette, cinema, bandes, repere, habillage, overlay]
etat: essai
version: 1
besoin: [dessin, gestes, polices]
conditions: En dernier calque des scènes de la page, avec les mêmes réglages. Pas sur scene-3d ni scene-hdr, qui ont déjà un grain et des bords (grain, vignette)
limites: Le grain alourdit le fichier : au-delà de 0,1 il fait des blocs dans une vidéo légère
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
origine: Motion Studio
---

Ni compteur ni code technique à l'écran par décoration : un repère ne sert que s'il aide à suivre.

```json
{"use": "finition", "props": {"vignette": 0.13, "grain": 0.05}}
```

Voir [[le-mot-est-l-acteur]].
