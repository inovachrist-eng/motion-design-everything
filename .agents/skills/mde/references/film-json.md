# Every setting a film accepts

The dictionary of the names used in `film.mdsl`. The page [film.md](film.md) is enough to start; this one serves when you look for a precise setting. How to write: [film-mdsl.md](film-mdsl.md). An unknown name in a layer is refused with the list of the right ones.

## At the top

`mde 5`, `title`, `direction { … }`, `asset`, `data`, then the scenes. Nothing else is needed.

## `direction`

| Key | Values | To know |
| --- | --- | --- |
| `format` | `16:9`, `9:16`, `1:1` | |
| `theme` | `light-editorial`, `dark-luxe`… | Changes nothing in scenes made of layers |
| `fps` | 24, 30, 60 | Respected in `production` only; `draft` and `preview` are at 24. 60 for very quick gestures |
| `bpm` | 60 to 200 | Each component then receives `temps`, the beat of the film. `analyze_rhythm` finds it |
| `loudness` | −24 to −10 | Whole-film mastering target in LUFS (−16 default, −14 social, peak −1 dBTP) |
| `soundtrack` | `./voix/musique.wav` | The soundtrack, as it is. May coexist with `music`, `soundbeds` and `cue` |
| `audioTrack` | `./voix/voix.wav` | The voice, with `syncMode audioTrack` and `voiceSource audioTrack`. May coexist with `music`, `soundbeds` and `cue` |
| `music` | `{ path ./medias/fond.mp3, volume 0.11 }` | **Background** music, looped: fades in over 1.5 s and ducks under the voice |
| `soundbeds` | `[{ fromScene rue, toScene port, src ./medias/vent.mp3, volume 0.08, fadeSec 0.6 }]` | An ambience from one scene to another |
| `sfx` | `true`, `false` | `false` silences the sounds of `transition { sfx }`. No sound is ever added by itself; `cue` always plays |
| `genre` | `tuto`, `pub`, `documentaire`… | The kind of film: its loudness, its number of sounds, its music under the voice ([son-genres.md](son-genres.md)). `loudness` wins |
| `captions` | `true`, `false` | Subtitles of the voice |
| `defaultTransition` | `{ type dissolve, duration 0.4 }` | The transition when a scene says nothing about it |

The simplest for a film with voice and music: mix the two beforehand, and give the result as `audioTrack`.

## Files

- `asset rue image ./medias/rue.jpg`; types `image`, `video`, `audio`, `modele`. Read as `$assets.rue`.
- `data ventes ./donnees/ventes.json`. Read as `$data.ventes.paris.0`. A transcription of the voice goes here: `$voice.budget` gives the second when this word is said, `"$voice.budget#2"` the second time.

## A scene

`scene <id> "<title>" <duration> { … }`: 20 s at most; under 1.5 s without a voice, a simple warning: good for fast editing. Inside:

- `narrationMode`: `silent` without a voice.
- `cue 1.2s impact-sub-sismique { volume -6dB, pitch 0.9 }`: a strong moment with a built-in name, atelier sound id, or `./path`. Always plays.
- `transition { type cut, duration 0 }`: `cut`, `dissolve`, `fadeblack`, `circleopen`, `zoomin`.
- **One** of the three: `layer`s, `use` and `props`, or `customHtmlRef ./scene.html` (a full page, [page.md](page.md)).

A scene lasts a whole number of pictures: at 60 pictures per second, a duration set on the music is rounded to the sixtieth (1.875 s → 1.883333 s), and the next one makes up the gap.

## A layer

`layer <what> { … }`, where what is an item of the atelier, `./fichier.tsx`, `image`, `video`, `fond`, `scene-3d` or `scene-hdr`. `place`, `marge`, `style`, `de` and `a` belong to the layer; everything else goes to the component.

Each component receives, besides its settings:

| Name | What it is |
| --- | --- |
| `t` | the second of the scene |
| `duree` | the duration of the scene |
| `film` | the second of the whole film: for what crosses several scenes |
| `temps` | the beat of the film, if `bpm` is given: `temps % 1` is 0 on the hit |
| `project`, `anchors` | only inside a scene with `scene-3d`/`scene-hdr`: `project([x, y, z])` -> `{ x, y, px, py, depth, visible }`, and named object positions |

## Render

`project_render`: `draft` (small, fast), `preview` (medium), `production` (the real one). `project_share` then makes a light copy to send, 10 MB if you say nothing. `project_export` makes a looping GIF, an MP4 under a size, or a zip of the whole project.
