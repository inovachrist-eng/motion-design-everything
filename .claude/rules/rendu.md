---
paths:
  - "scripts/render-artistique.mjs"
  - "scripts/bench-rendu.mjs"
  - "packages/artistique/**"
  - "packages/atelier-depart/**"
---
# Rendu des films

- Chemin normal : la page est dessinée dans un canevas et ses pixels bruts vont à FFmpeg. `--pictures photo` rend l'ancien chemin.
- Trois photos par scène contrôlent le chemin direct. Un écart remet la scène en photo : ne pas élargir le seuil pour gagner du temps.
- Le navigateur garde environ 12 Mo par image : le ménage toutes les 20 images est obligatoire.
- Mesurer avec `scripts/bench-rendu.mjs`, sans autre rendu en cours. Bruit habituel : 5 à 15 %.
- Le script Node pèse environ 1 % du processeur pendant un rendu : le réécrire n'accélère presque rien.
- Marche par cônes sans voisins : éteinte d'office, elle fait des carrés sombres sur certains monuments.
