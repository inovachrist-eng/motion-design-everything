# Everything film.json accepts

The page [film.md](film.md) is enough to start. This one serves when you look for a precise setting. An unknown name in a layer is refused with the list of the right ones.

## At the top

`$schema`: `"mde/v5"`, `schemaVersion`: `"5.0.0"`, `title`, `direction`, `imports`, `scenes`.

## `direction`

| Key | Values | To know |
| --- | --- | --- |
| `format` | `16:9`, `9:16`, `1:1` | |
| `theme` | `light-editorial`, `dark-luxe`… | Changes nothing in scenes made of layers |
| `fps` | 24, 30, 60 | Respected in `production` only; `draft` and `preview` are at 24. 60 for very quick gestures |
| `bpm` | 60 to 200 | Each component then receives `temps`, the beat of the film. `analyze_rhythm` finds it |
| `soundtrack` | `"./voix/musique.wav"` | **The soundtrack, as it is**: no fade, no volume change, no added compression. For a film without a voice |
| `audioTrack` | `"./voix/voix.wav"` | The voice, with `"syncMode": "audioTrack"` and `"voiceSource": "audioTrack"`. Not with `soundtrack` |
| `music` | `{ "path": "./medias/fond.mp3", "volume": 0.11 }` | **Background** music, looped: comes in over 1.5 s and fades under the voice of the scenes. Without `audioTrack` or `soundtrack` |
| `soundbeds` | `[{ "fromScene": "rue", "toScene": "port", "src": "./medias/vent.mp3", "volume": 0.08, "fadeSec": 0.6 }]` | An ambience from one scene to another. Same limits as `music` |
| `sfx` | `true`, `false` | Automatic sound effects at the transitions |
| `captions` | `true`, `false` | Subtitles of the voice |
| `defaultTransition` | `{ "type": "dissolve", "duration": 0.4 }` | The transition when a scene says nothing about it |

The simplest for a film with voice and music: mix the two beforehand, and give the result as `audioTrack`.

## `imports`

- `assets`: `{ "rue": { "type": "image", "src": "./medias/rue.jpg" } }`; types `image`, `video`, `audio`, `modele`. Read as `"$assets.rue"`.
- `data`: `{ "ventes": "./donnees/ventes.json" }`. Read as `"$data.ventes.paris.0"`. A transcription of the voice goes here: `"$voice.budget"` gives the second when this word is said, `"$voice.budget#2"` the second time.

## A scene

`id`, `title`, `durationSec` (20 at most; under 1.5 s without a voice, a simple warning: good for fast editing), `narrationMode` (`silent` without a voice), `cues` (strong moments: `{ "atSec": 1.2, "sfx": "pop-card" }`), `transition` (`type`: `cut`, `dissolve`, `fadeblack`, `circleopen`, `zoomin`; `duration`), and **one** of the three: `layers`, `use` + `props`, or `customHtmlRef` (a full page, [page.md](page.md)).

A scene lasts a whole number of pictures: at 60 pictures per second, a duration set on the music is rounded to the sixtieth (1.875 s → 1.883333 s), and the next one makes up the gap.

## A layer

`use` (item of the atelier, `./fichier.tsx`, `image`, `video`, `fond`, `scene-3d`), `props`, `place`, `marge`, `style`, `de`, `a`.

Each component receives, besides its `props`:

| Name | What it is |
| --- | --- |
| `t` | the second of the scene |
| `duree` | the duration of the scene |
| `film` | the second of the whole film: for what crosses several scenes |
| `temps` | the beat of the film, if `direction.bpm` is given: `temps % 1` is 0 on the hit |

## Render

`project_render`: `draft` (small, fast), `preview` (medium), `production` (the real one). `project_share` then makes a light copy to send, 10 MB if you say nothing. `project_export` makes a looping GIF, an MP4 under a size, or a zip of the whole project.
