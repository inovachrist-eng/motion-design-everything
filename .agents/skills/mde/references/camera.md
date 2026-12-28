# Caméra, profondeur et 3D

Bouge la caméra quand « ça bouge parce que… » a une réponse : découvrir, s'approcher, relier deux idées, révéler l'échelle. Sinon, laisse-la tranquille et fais bouger le sujet.

## Choisir le relief

| Ce qu'il faut montrer | Prends |
| --- | --- |
| Un lieu, une photo, une ambiance | `plans-en-profondeur` (atelier) : trois plans, le fond est une vraie image. Le premier choix |
| Un désert, un temple, une ville, la mer, un studio de produit | `monde-3d` (atelier) : lieu, heure et mouvement en une ligne |
| Plusieurs choses à présenter | `cartes-en-orbite` (atelier) |
| Un objet qui illustre un mot, dans un long documentaire à voix | Les objets en volume : [format.md](format.md) |
| Un volume, une échelle, un voyage sans coupure entre des idées | `spatial-world`, ci-dessous |

Un film entièrement en 3D lasse : garde-la pour une ou deux scènes, et reviens au réel.

Lumière, matière, personnages : [volume.md](volume.md).

## Le monde en 3D

Une scène avec `"layout": "spatial-world"` et `content`, à la place de `layers` :

```json
{ "id": "monde", "layout": "spatial-world", "title": "La ville", "narrationMode": "silent", "durationSec": 8,
  "transition": { "type": "cut", "duration": 0 }, "cues": [{ "atSec": 1.5 }, { "atSec": 3.5 }, { "atSec": 5.5 }],
  "content": {
    "zones": [{ "key": "z1", "kind": "tower-duel", "startSec": 0, "endSec": 8, "fogHex": "#14252f", "zenithHex": "#0b1620", "horizonHex": "#2b4a5a", "accentHex": "#e8501f" }],
    "cameraWaypoints": [
      { "atSec": 0, "eye": [0, 300, 1500], "target": [0, 240, -300], "fovDeg": 50 },
      { "atSec": 4, "eye": [-520, 340, 560], "target": [0, 230, -300], "fovDeg": 48, "rollDeg": -2 },
      { "atSec": 8, "eye": [620, 420, 260], "target": [260, 420, -900], "fovDeg": 50 }],
    "meshes": [
      { "key": "arche", "type": "portal-arch", "position": [0, 0, 0], "enterSec": 0, "colorHex": "#e8904a" },
      { "key": "tour", "type": "monolith-tower", "position": [260, 0, -520], "enterSec": 0.9, "width": 150, "depth": 150, "height": 460, "dropFromY": 700 }],
    "callouts": [{ "key": "n", "position": [260, 660, -520], "enterSec": 6.4, "exitSec": 8, "headline": "460", "subline": "ventes", "size": "hero", "surface": "bare-dark" }] } }
```

- **Repère :** `[x, y, z]`, x vers la droite, y vers le haut, le sol à 0 ; la caméra part de z positif et avance vers z négatif.
- **Caméra :** `eye` où elle est, `target` ce qu'elle regarde, `fovDeg` la largeur de vue (42 à 55), `rollDeg` l'inclinaison (3 au plus). MDE trace une courbe douce entre les points : trois ou quatre suffisent pour 8 s. `focusDist` et `aperture` floutent les photos placées ailleurs.
- **Formes (`type`) :** `portal-arch`, `monolith-tower` (`width`, `depth`, `height`, `dropFromY`), `balance-beam-3d` (`beamLength`, `tiltDeg`), `ribbon-curve-3d` (`points`), `audio-spectrum-3d`, `torus-ring-3d` (`radius`, `segments` : `frac`, `colorHex`, `extrudeY`), `circuit-loop-3d`, `pyramid-3d` (`cohorts`), `diverging-bridge-3d` (`posValue`, `negValue`), `chronicle-corridor-3d` (`stelaeCount`).
- **En plus :** `plates` (photos dans l'espace : `src`, `position`, `enterSec`, `exitSec`), `shockwaves` (`atSec`, `center`).
- Un `callout` reste toujours dans le cadre : s'il touche son objet, relève `target`, pas le texte.
- Une hauteur qui montre un chiffre lui est proportionnelle. Ici, les nombres s'écrivent dans la scène : recopie-les avec soin.

## Regarder

Aperçu à chaque point de passage **et entre deux** : c'est là que la caméra traverse un objet ou perd le sujet. Corrige `eye` d'abord, `target` ensuite. À chaque arrêt, un seul sujet, bien plus grand que le reste.

## Ailleurs

Mises en page prêtes : `cameraMove` (`zoom-in`, `zoom-out`, `pan-left`, `pan-right`, `pan-up`, `pan-down`) est une entrée, et l'action de repère `camera-punch` appuie un mot. Longs documentaires : la caméra voyage seule d'une idée à la suivante.
