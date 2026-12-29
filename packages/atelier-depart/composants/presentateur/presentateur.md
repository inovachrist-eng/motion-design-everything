---
nom: Présentateur
type: composant
resume: La personne filmée, bien cadrée, qui se déplace dans l'image pour laisser la place au dessin de ce qu'elle raconte
nom-en: Presenter
resume-en: The filmed person, well framed, who moves in the picture to make room for the drawing of what they say
mots: [visage, personne, filme, webcam, face, camera, moi, interview, bulle, gros-plan, cadre, video, youtube, tiktok, presenter, person, filmed, me, bubble, close-up, frame, talking head]
etat: essai
version: 1
besoin: [rythme]
conditions: une vidéo passée par project_prepare_video ; le visage lu sur la planche quadrillée
conditions-en: a video that went through project_prepare_video; the face read on the ruled sheet
limites: ne détoure pas la personne ; le dessin se met à côté ou devant, pas derrière elle
limites-en: does not cut the person out; the drawing goes beside or in front, not behind them
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#12161c", "vers": "#05070a" } },
  { "use": "presentateur", "props": { "video": "$assets.moi-1", "visage": { "x": 0.5, "y": 0.42 }, "cadres": [{ "a": 0, "cadre": "plein" }, { "a": 2.4, "cadre": "gauche" }] } }
] }
```

- Put a `fond` underneath: it appears as soon as the person makes room.
- Change the frame when the subject changes, never to decorate: every 4 to 8 seconds.
- `plein` for what is said to someone, `serre` for the sentence that counts, `gauche` or `droite` when there is something to see, `bulle` when the screen shown takes everything, `parti` for a [[carton]].
- The drawing starts 0.2 s after the person has moved aside.
- The live words: [[sous-titres]]. To show beside: [[code-qui-s-ecrit]], [[ecran-montre]], [[courbe]], [[grand-chiffre]].
