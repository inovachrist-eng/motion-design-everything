# La page sur mesure

Une scène `custom-tailwind` dont l'image est une page HTML, dessinée à la seconde près. À choisir pour un film muet, une échelle graduée, du code, une visite de page, un schéma précis.

## Le projet

```json
{
  "$schema": "mde/v5", "schemaVersion": "5.0.0", "title": "Ventes 2026",
  "direction": { "format": "16:9", "theme": "light-editorial", "fps": 30, "syncMode": "fixed", "voiceSource": "silent", "captions": false, "hideFooter": true, "sfx": false },
  "imports": {
    "data": { "ventes": "./ventes.json" },
    "assets": { "boutique": { "type": "image", "src": "./medias/boutique.jpg" } }
  },
  "scenes": [{ "id": "ventes", "layout": "custom-tailwind", "title": "Ventes 2026", "narrationMode": "silent",
    "durationSec": 12, "cues": [{ "atSec": 1 }, { "atSec": 4.5 }, { "atSec": 8 }], "customHtmlRef": "./scene.html" }]
}
```

- **Avec une voix :** `"syncMode": "audioTrack", "voiceSource": "audioTrack", "audioTrack": "./voix.wav"`, la durée de la scène égale à celle de la voix, le texte dit dans `voiceover`, et la transcription dans `imports.data`.
- `cues` : les secondes où quelque chose change. Le validateur s'en sert pour repérer un film figé.
- 20 s par scène au plus. Au-delà, couper en deux scènes avec `"transition": { "type": "cut", "duration": 0 }`.
- Deux scènes peuvent utiliser la même page : `MDE.startSec` dit où commence la scène dans le film. Dessiner avec `t + MDE.startSec` rend la coupe invisible.

## Ce que reçoit la page : `window.MDE`

| Nom | Rôle |
| --- | --- |
| `MDE.data.ventes` | Le JSON importé. **Ne jamais recopier un chiffre à la main.** |
| `MDE.media.boutique` | L'image importée, à mettre dans `src` ou `background` |
| `MDE.play(canvas, MDE.media.atelier, s)` | Dessine la seconde `s` d'une vidéo importée (`"type": "video"`, 20 s au plus) dans un `<canvas>`. Le moteur attend l'image. Demander une seconde hors de la vidéo arrête le rendu |
| `MDE.words`, `MDE.at('budget', 1)` | Les mots de la voix ; la seconde de la scène où un mot est dit, première fois |
| `MDE.startSec`, `MDE.durationSec` | Début de la scène dans le film, et sa durée |
| `MDE.onTime((t) => …)` | Dessine l'image de la seconde `t` |
| `MDE.seg(t, début, durée)` | De 0 à 1, régulier |
| `MDE.enter(t, début, durée)` | De 0 à 1, arrivée douce : pour ce qui apparaît |
| `MDE.move(t, début, durée)` | De 0 à 1, doux aux deux bouts : pour ce qui se déplace |
| `MDE.lerp(a, b, x)`, `MDE.clamp(x)` | Mélange et bornes |

Une erreur dans la page arrête le rendu et donne la seconde fautive.

## Règles de la page

1. Un conteneur `position:fixed; inset:0; width:1920px; height:1080px; overflow:hidden` (1080 × 1920 en vertical). Sans lui, la page est réduite à une colonne centrale.
2. **L'image dépend seulement de `t`.** Pas de `requestAnimationFrame`, `setTimeout`, transition CSS, `Math.random` ni date.
3. Tous les temps dans un seul objet en haut du script : `const T = { titre: 0.2, courbe: 1, total: 8 }`.
4. Positions calculées depuis les données par une seule fonction d'échelle ; les étiquettes suivent leur point.
5. Déplacer avec `transform` ou les attributs SVG, un seul élément par chose qui bouge : le point qui devient barre est le même objet.
6. Rien ne vient d'Internet : polices du système (`Segoe UI`, `Bahnschrift`, `Cascadia Code`) ou fichiers du projet.
7. Largeur d'un texte : la mesurer (`getBBox`, `getBoundingClientRect`), ne pas la deviner.

## Recettes qui ont bien marché

- **Récit filmé :** une vraie vidéo plein cadre par phrase (`MDE.play`), un lent zoom, un dégradé sombre sous le texte, un seul gros mot. Un objet dessiné traverse les plans et relie l'histoire. Exemple : `entrainement/2/v8`.
- **Année dans l'image :** un calque noir au texte blanc en `mix-blend-mode: multiply` montre la vidéo dans les chiffres, puis la caméra traverse un chiffre.
- **Frise à l'échelle :** `x = lerp(gauche, droite, (année - min) / (max - min))`, graduations discrètes. Un grand vide entre deux dates se montre : la caméra le parcourt.
- **Courbe puis détail :** le dernier point grossit en colonne, la colonne se découpe, les morceaux rejoignent leur place.
- **Code avant puis après :** un `span` par morceau. Ce qui existe des deux côtés se déplace, le reste s'efface ou s'écrit. 44 px au moins.
- **Visite d'une page web :** la capture entière sur un plan en `perspective`, la caméra voyage et s'arrête 1,5 s sur chaque sujet, assez près pour lire.
- **Boucle :** les mêmes cartes restent à l'écran, seul leur état change au rythme de la voix.
- **Une seule photo :** elle remplit le cadre, un lent mouvement va vers le sujet, le texte se pose sur une zone calme.
