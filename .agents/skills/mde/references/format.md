# Le film à voix : `mde/v9`

> Page générée depuis le code par `npm run docs:sync`. Ne pas la modifier à la main. Exemple complet : [film.json](../exemples/voix/film.json).

## Structure

Projet `{ $schema, title, transcriptRef, profile, fps, assets, acts }` → acte `{ key, sequences }` → séquence `{ key, scenes }` → scène `{ key, idea, beats, mood?, decor?, enter? }` → temps `{ key, say, function, show, camera }`.

- `transcriptRef` : la transcription alignée. `say` la recopie mot pour mot ; vide, c'est une respiration.
- `assets.<nom>` : `{ src, manifest, plans? }`. `manifest` est la fiche de l'image, `plans` le dossier de ses plans découpés.
- `profile` : `documentary.no-actor`, sauf si un personnage validé existe.
- `mood` : `paper`, `night`, `accent`. `enter` : `slide`, `rise`, `dive`, `card`, `doors`, `window`, `sheet`, `page`. `decor` : une image de `assets`, teintée derrière la scène. Sans ces champs, le moteur choisit.
- `function` : `figure`, `comparison`, `trend`, `context`, `testimony`, `mechanism`, `question`, `statement`, `rupture`.

## Objets (`show`)

Champs communs : `key`, `place`, `size?`, `tone?`, `on?`, `lifecycle?`, `exitMotion?`, `until?`, `sharedKey?`.

- `place` : `full`, `main`, `center`, `left`, `right`, `inset`, `lower`, `top`. `size` : `hero`, `title`, `body`, `label`. `tone` : `ink`, `muted`, `accent`, `secondary`, `positive`, `warning`.
- `lower` ne tient qu'une ligne en `body`. Un titre sur une photo va en `main`, un seul grand mot ou chiffre en `center`.
- `on` : le mot de la voix qui fait entrer l'objet, ou un de ses morceaux.
- `exitMotion` : `recede`, `slide-out`, `collapse`, `dissolve`, `cut-with-scene`. `until` : `beat`, `scene`. `lifecycle` : `ephemeral`, `morph-carrier`, `act-anchor`.
- `sharedKey` : le même nom sur deux objets de scènes voisines transforme l'un en l'autre.

| `kind` | Champs propres |
| --- | --- |
| `number` | `value`, `unit?`, `source?`, `icon?`, `art?` |
| `text` | `text`, `icon?`, `mark?`, `art?` |
| `quote` | `text`, `author`, `source?` |
| `bar-chart` | `unit`, `source?`, `data` |
| `line-chart` | `unit`, `source?`, `data` |
| `donut` | `unit`, `source?`, `data` |
| `balance` | `unit`, `source?`, `data` |
| `flow` | `nodes`, `links` |
| `tree` | `nodes`, `links` |
| `timeline` | `nodes` |
| `matrix` | `source?`, `columns`, `rows` |
| `clip` | `asset`, `must?` |
| `photo` | `asset`, `must?` |
| `document` | `asset`, `must?` |
| `actor` | `pose`, `emotion` |
| `scene3d` | `depicts`, `purpose?`, `value?`, `readsFrom?` |

- `data` : `{ id, label, value, tone?, on? }`. `nodes` : `{ id, label, detail?, icon?, on? }`. `links` : paires d'`id`. `rows` : `{ id, label, cells, on? }`.
- `art` place un grand emblème à côté du texte ou du chiffre ; il lui faut un `icon`. `mark` souligne des mots.
- Icônes : `arrow-down-right`, `arrow-up-right`, `baby`, `banknote`, `briefcase`, `building`, `calendar`, `car`, `chart-line`, `circle-question-mark`, `clock`, `coins`, `cpu`, `eye`, `factory`, `flame`, `gift`, `globe`, `graduation-cap`, `hand-coins`, `handshake`, `hard-hat`, `heart-pulse`, `hospital`, `hourglass`, `house`, `landmark`, `life-buoy`, `lock`, `megaphone`, `mic`, `mountain`, `newspaper`, `percent`, `piggy-bank`, `receipt`, `refresh-cw`, `repeat`, `scale`, `search`, `shield-check`, `shopping-cart`, `snowflake`, `store`, `train-front`, `trending-down`, `trending-up`, `tv`, `umbrella`, `user`, `users`, `vote`, `wallet`, `zap`.

## Caméra

`mode` : `hold`, `push`, `pull`, `track`, `reveal`, `rack`. `framing` : `wide`, `medium`, `close`. `transitionStyle` : `smooth`, `snappy`, `cut`. `continuity` : `carry`, `reset`. `subject` est la clé d'un objet, ou d'un de ses morceaux : `"ventes.paris"`.

## Seuils contrôlés

| Règle | Valeur |
| --- | --- |
| Durée d'un temps | 1.5 à 8 s |
| Texte le plus petit accepté | 22 px ; viser bien plus grand |
| Même composition de suite | 2 au plus |
| Image immobile | 3 s au plus |
| Respiration | 5 s par tranche de 60 s |
| Part minimale d'images réelles | 10 % |
