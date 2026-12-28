# Tout ce que film.json accepte

La page [film.md](film.md) suffit pour commencer. Celle-ci sert quand tu cherches un réglage précis. Un nom inconnu dans un calque est refusé avec la liste des bons.

## En tête

`$schema` : `"mde/v5"`, `schemaVersion` : `"5.0.0"`, `title`, `direction`, `imports`, `scenes`.

## `direction`

| Clé | Valeurs | À savoir |
| --- | --- | --- |
| `format` | `16:9`, `9:16`, `1:1` | |
| `theme` | `light-editorial`, `dark-luxe`… | Ne change rien aux scènes faites de calques |
| `fps` | 24, 30, 60 | Respecté en `production` seulement ; `draft` et `preview` sont à 24. 60 pour des gestes très vifs |
| `bpm` | 60 à 200 | Chaque composant reçoit alors `temps`, le battement du film. `analyze_rhythm` le trouve |
| `soundtrack` | `"./voix/musique.wav"` | **La bande-son, telle quelle** : ni fondu, ni volume changé, ni compression ajoutée. Pour un film sans voix |
| `audioTrack` | `"./voix/voix.wav"` | La voix, avec `"syncMode": "audioTrack"` et `"voiceSource": "audioTrack"`. Pas avec `soundtrack` |
| `music` | `{ "path": "./medias/fond.mp3", "volume": 0.11 }` | Musique **de fond**, en boucle : entre en 1,5 s et s'efface sous la voix des scènes. Sans `audioTrack` ni `soundtrack` |
| `soundbeds` | `[{ "fromScene": "rue", "toScene": "port", "src": "./medias/vent.mp3", "volume": 0.08, "fadeSec": 0.6 }]` | Une ambiance de telle scène à telle scène. Mêmes limites que `music` |
| `sfx` | `true`, `false` | Bruitages d'office aux passages |
| `captions` | `true`, `false` | Sous-titres de la voix |
| `defaultTransition` | `{ "type": "dissolve", "duration": 0.4 }` | Le passage quand une scène n'en dit rien |

Le plus simple pour un film avec voix et musique : mélanger les deux avant, et donner le résultat en `audioTrack`.

## `imports`

- `assets` : `{ "rue": { "type": "image", "src": "./medias/rue.jpg" } }` ; types `image`, `video`, `audio`, `modele`. Se lit `"$assets.rue"`.
- `data` : `{ "ventes": "./donnees/ventes.json" }`. Se lit `"$data.ventes.paris.0"`. Une transcription de la voix se met ici : `"$voice.budget"` rend la seconde où ce mot est dit, `"$voice.budget#2"` la deuxième fois.

## Une scène

`id`, `title`, `durationSec` (20 au plus ; sous 1,5 s sans voix, un simple avertissement : bon pour un montage rapide), `narrationMode` (`silent` sans voix), `cues` (moments forts : `{ "atSec": 1.2, "sfx": "pop-card" }`), `transition` (`type` : `cut`, `dissolve`, `fadeblack`, `circleopen`, `zoomin` ; `duration`), et **un** des trois : `layers`, `use` + `props`, ou `customHtmlRef` (une page entière, [page.md](page.md)).

Une scène fait un nombre entier d'images : à 60 images par seconde, une durée calée sur la musique s'arrondit au soixantième (1,875 s → 1,883333 s), et la suivante rattrape l'écart.

## Un calque

`use` (élément de l'atelier, `./fichier.tsx`, `image`, `video`, `fond`, `scene-3d`), `props`, `place`, `marge`, `style`, `de`, `a`.

Chaque composant reçoit, en plus de ses `props` :

| Nom | Ce que c'est |
| --- | --- |
| `t` | la seconde de la scène |
| `duree` | la durée de la scène |
| `film` | la seconde du film entier : pour ce qui traverse plusieurs scènes |
| `temps` | le battement du film, si `direction.bpm` est donné : `temps % 1` vaut 0 sur le coup |

## Rendu

`project_render` : `draft` (petit, vite), `preview` (moyen), `production` (le vrai). `project_share` fait ensuite une copie légère à envoyer, 10 Mo si tu ne dis rien.
