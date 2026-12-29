---
nom: Écran montré
type: composant
resume: Une vraie capture ou un écran filmé, tenu dans un ordinateur ou un téléphone, où l'on s'approche de ce dont on parle
nom-en: Screen shown
resume-en: A real capture or a filmed screen, held in a computer or a phone, where we move closer to what is being talked about
mots: [ecran, capture, application, site, telephone, ordinateur, clic, demo, tutoriel, logiciel, interface, zoom, souris, screen, screenshot, app, website, phone, computer, click, software, mouse]
etat: essai
version: 1
besoin: [rythme]
conditions: une capture de 1600 pixels de large au moins pour s'approcher sans flou
conditions-en: a capture at least 1600 pixels wide to move closer without blur
limites: masque les données personnelles de la capture avant de la prendre
limites-en: hide the personal data of the capture before taking it
origine: Motion Studio
---

```json
{ "layers": [
  { "use": "fond", "props": { "couleur": "#e9e4da", "vers": "#c9c0b0" } },
  { "use": "ecran-montre", "props": { "image": "$assets.rue", "appareil": "ordinateur", "regards": [{ "a": 1.6, "x": 0.3, "y": 0.4, "zoom": 2.2, "clic": true }, { "a": 4.5, "x": 0.5, "y": 0.5, "zoom": 1 }] } }
] }
```

- One look per sentence. Come back to the whole screen before going elsewhere, so as not to lose the viewer.
- Beside [[presentateur]] on the left: `"x": 0.7, "taille": 0.5`. When the screen takes everything, the person goes to `bulle`.
