# The voiced film: `mde/v9`

> Page generated from the code by `npm run docs:sync`. Do not edit it by hand. Complete example: [film.mdsl](../exemples/voix/film.mdsl).

## Structure

Project `{ $schema, title, transcriptRef, profile, fps, assets, acts }` → act `{ key, sequences }` → sequence `{ key, scenes }` → scene `{ key, idea, beats, mood?, decor?, enter? }` → beat `{ key, say, function, show, camera }`.

- `transcriptRef`: the aligned transcription. `say` copies it word for word; empty, it is a breath.
- `assets.<name>`: `{ src, manifest, plans? }`. `manifest` is the card of the image, `plans` the folder of its cut-out layers.
- `profile`: `documentary.no-actor`, unless an approved character exists.
- `mood`: `paper`, `night`, `accent`. `enter`: `slide`, `rise`, `dive`, `card`, `doors`, `window`, `sheet`, `page`. `decor`: an image of `assets`, tinted behind the scene. Without these fields, the engine chooses.
- `function`: `figure`, `comparison`, `trend`, `context`, `testimony`, `mechanism`, `question`, `statement`, `rupture`.

## Objects (`show`)

Common fields: `key`, `place`, `size?`, `tone?`, `on?`, `lifecycle?`, `exitMotion?`, `until?`, `sharedKey?`.

- `place`: `full`, `main`, `center`, `left`, `right`, `inset`, `lower`, `top`. `size`: `hero`, `title`, `body`, `label`. `tone`: `ink`, `muted`, `accent`, `secondary`, `positive`, `warning`.
- `lower` holds only one line in `body`. A title on a photo goes in `main`, a single large word or number in `center`.
- `on`: the word of the voice that brings in the object, or one of its pieces.
- `exitMotion`: `recede`, `slide-out`, `collapse`, `dissolve`, `cut-with-scene`. `until`: `beat`, `scene`. `lifecycle`: `ephemeral`, `morph-carrier`, `act-anchor`.
- `sharedKey`: the same name on two objects of neighbouring scenes turns one into the other.

| `kind` | Own fields |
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

- `data`: `{ id, label, value, tone?, on? }`. `nodes`: `{ id, label, detail?, icon?, on? }`. `links`: pairs of `id`. `rows`: `{ id, label, cells, on? }`.
- `art` places a large emblem beside the text or the number; it needs an `icon`. `mark` underlines words.
- Icons: `arrow-down-right`, `arrow-up-right`, `baby`, `banknote`, `briefcase`, `building`, `calendar`, `car`, `chart-line`, `circle-question-mark`, `clock`, `coins`, `cpu`, `eye`, `factory`, `flame`, `gift`, `globe`, `graduation-cap`, `hand-coins`, `handshake`, `hard-hat`, `heart-pulse`, `hospital`, `hourglass`, `house`, `landmark`, `life-buoy`, `lock`, `megaphone`, `mic`, `mountain`, `newspaper`, `percent`, `piggy-bank`, `receipt`, `refresh-cw`, `repeat`, `scale`, `search`, `shield-check`, `shopping-cart`, `snowflake`, `store`, `train-front`, `trending-down`, `trending-up`, `tv`, `umbrella`, `user`, `users`, `vote`, `wallet`, `zap`.

## Camera

`mode`: `hold`, `push`, `pull`, `track`, `reveal`, `rack`. `framing`: `wide`, `medium`, `close`. `transitionStyle`: `smooth`, `snappy`, `cut`. `continuity`: `carry`, `reset`. `subject` is the key of an object, or of one of its pieces: `"ventes.paris"`.

## Checked limits

| Rule | Value |
| --- | --- |
| Duration of a beat | 1.5 to 8 s |
| Smallest text accepted | 22 px; aim much larger |
| Same composition in a row | 2 at most |
| Still picture | 3 s at most |
| Breath | 5 s per stretch of 60 s |
| Minimum share of real images | 10% |
