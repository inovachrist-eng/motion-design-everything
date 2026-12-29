---
nom: Photo éclairée
type: composant
resume: Une vraie photo dans le noir, qu'une bougie, la lune ou le jour découvre peu à peu : l'image fixe devient un plan de cinéma
nom-en: Lit photo
resume-en: A real photo in the dark, that a candle, the moon or daylight uncovers little by little: the still image becomes a cinema shot
mots: [photo, lampe, lumiere, bougie, nuit, archive, statue, visage, objet, musee, documentaire, reveler, lamp, light, candle, night, face, object, museum, documentary, reveal]
etat: essai
version: 1
besoin: [monde-3d, rythme]
conditions: une photo nette, de 1600 pixels de large au moins, avec un sujet clair ; pour un objet, une archive, un lieu, un visage
conditions-en: a sharp photo, at least 1600 pixels wide, with a clear subject; for an object, an archive, a place, a face
limites: ne sépare pas les plans ; une photo déjà en contre-jour ou très sombre reste illisible ; demande WebGL2
limites-en: does not separate the planes; a photo already backlit or very dark stays unreadable; needs WebGL2
preuve: technique tirée de « Dark in Nubia », rendu et regardé le 27 décembre 2026
preuve-en: technique drawn from "Dark in Nubia", rendered and looked at on 27 December 2026
origine: Motion Studio
---

```json
{ "use": "photo-eclairee", "props": { "image": "$assets.rue", "lampe": "bougie", "de": "bas-gauche", "vers": "centre" } }
```

- The light ends on what the sentence names. A single idea: finding it in the dark.
- `lune` removes almost all the colour: photos from different sources look as if they come from the same film. See [[une-lumiere-relie-tout]].
- For a place with depth, prefer [[plans-en-profondeur]]. For the choice of the photo, [[de-vraies-images]].
