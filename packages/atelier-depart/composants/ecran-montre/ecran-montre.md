---
nom: Écran montré
type: composant
resume: Une vraie capture ou un écran filmé, tenu dans un ordinateur ou un téléphone, où l'on s'approche de ce dont on parle
mots: [ecran, capture, application, site, telephone, ordinateur, clic, demo, tutoriel, logiciel, interface, zoom, souris]
etat: essai
version: 1
besoin: [rythme]
conditions: une capture de 1600 pixels de large au moins pour s'approcher sans flou
limites: masque les données personnelles de la capture avant de la prendre
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#e9e4da", "vers": "#c9c0b0" } },
  { "use": "ecran-montre", "props": { "image": "$assets.rue", "appareil": "ordinateur", "regards": [{ "a": 1.6, "x": 0.3, "y": 0.4, "zoom": 2.2, "clic": true }, { "a": 4.5, "x": 0.5, "y": 0.5, "zoom": 1 }] } }
] }
```

- Un regard par phrase. Revenir à l'écran entier avant d'aller ailleurs, pour ne pas perdre le spectateur.
- À côté de [[presentateur]] à gauche : `"x": 0.7, "taille": 0.5`. Quand l'écran prend tout, la personne passe en `bulle`.
