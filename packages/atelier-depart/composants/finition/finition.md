---
nom: Finition
type: composant
resume: Le dernier calque de chaque scène : bords, grain, bandes et repère, pour que tout le film ait le même regard
nom-en: Finish
resume-en: The last layer of each scene: edges, grain, bars and marker, so that the whole film has the same look
mots: [finition, grain, vignette, cinema, bandes, repere, habillage, overlay, finish, cinematic, bars, marker, film grain]
etat: essai
version: 1
besoin: [dessin, gestes, polices]
conditions: En dernier calque des scènes de la page, avec les mêmes réglages. Pas sur scene-3d ni scene-hdr, qui ont déjà un grain et des bords (grain, vignette)
conditions-en: As the last layer of the scenes of the page, with the same settings. Not on scene-3d nor scene-hdr, which already have a grain and edges (grain, vignette)
limites: Le grain alourdit le fichier : au-delà de 0,1 il fait des blocs dans une vidéo légère
limites-en: The grain makes the file heavier: beyond 0.1 it makes blocks in a light video
preuve: Vu dans le showreel v02, 1080p à 60 images par seconde, le 28 décembre 2026
preuve-en: Seen in the showreel v02, 1080p at 60 pictures per second, on 28 December 2026
origine: Motion Studio
---

No counter and no technical code on screen as decoration: a marker serves only if it helps to follow.

```json
{"use": "finition", "props": {"vignette": 0.13, "grain": 0.05}}
```

See [[le-mot-est-l-acteur]].
