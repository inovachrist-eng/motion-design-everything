---
nom: Présentateur
type: composant
resume: La personne filmée, bien cadrée, qui se déplace dans l'image pour laisser la place au dessin de ce qu'elle raconte
mots: [visage, personne, filme, webcam, face, camera, moi, interview, bulle, gros-plan, cadre, video, youtube, tiktok, presenter]
etat: essai
version: 1
besoin: [rythme]
conditions: une vidéo passée par project_prepare_video ; le visage lu sur la planche quadrillée
limites: ne détoure pas la personne ; le dessin se met à côté ou devant, pas derrière elle
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#12161c", "vers": "#05070a" } },
  { "use": "presentateur", "props": { "video": "$assets.moi-1", "visage": { "x": 0.5, "y": 0.42 }, "cadres": [{ "a": 0, "cadre": "plein" }, { "a": 2.4, "cadre": "gauche" }] } }
] }
```

- Mets un `fond` dessous : il apparaît dès que la personne laisse la place.
- Change de cadre quand le sujet change, jamais pour décorer : toutes les 4 à 8 secondes.
- `plein` pour ce qui se dit à quelqu'un, `serre` pour la phrase qui compte, `gauche` ou `droite` quand il y a quelque chose à voir, `bulle` quand l'écran montré prend tout, `parti` pour un [[carton]].
- Le dessin démarre 0,2 s après que la personne s'est poussée.
- Les mots en direct : [[sous-titres]]. À montrer à côté : [[code-qui-s-ecrit]], [[ecran-montre]], [[courbe]], [[grand-chiffre]].
