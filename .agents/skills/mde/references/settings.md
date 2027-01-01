# Every setting a film accepts

The dictionary of the names used in `film.mdsl`, all in English: the language refuses the internal names of the engines (`matiere`, `fond`, `bas-gauche`…) and gives the English word. The complete auto-generated dictionary is in [ref-mdsl.md](ref-mdsl.md). The page [film.md](film.md) is enough to start; this one serves when you look for a precise setting. How to write: [film-mdsl.md](film-mdsl.md). An unknown name in a layer is refused with the list of the right ones.

## At the top

`mde 5`, `title`, `direction { … }`, `asset`, `data`, then the scenes. Nothing else is needed.

## `direction`

| Key | Values | To know |
| --- | --- | --- |
| `format` | `16:9`, `9:16`, `1:1` | |
| `theme` | `light-editorial`, `dark-luxe`… | Changes nothing in scenes made of layers |
| `fps` | 24, 30, 60 | Respected in `production` only; `draft` and `preview` are at 24. 60 for very quick gestures |
| `bpm` | 60 to 200 | Each component then receives `beat` (legacy alias `temps`), the beat of the film. `analyze_rhythm` finds it |
| `loudness` | −24 to −10 | Whole-film mastering target in LUFS (−16 default, −14 social, peak −1 dBTP) |
| `soundtrack` | `./voix/musique.wav` | The soundtrack, as it is. May coexist with `music`, `soundbeds` and `cue` |
| `audioTrack` | `./voix/voix.wav` | The voice, with `syncMode audioTrack` and `voiceSource audioTrack`. May coexist with `music`, `soundbeds` and `cue` |
| `music` | `{ path ./medias/fond.mp3, volume 0.11 }` | **Background** music, looped: fades in over 1.5 s and ducks under the voice |
| `soundbeds` | `[{ fromScene street, toScene harbour, src ./medias/vent.mp3, volume 0.08, fadeSec 0.6 }]` | An ambience from one scene to another |
| `sfx` | `true`, `false` | `false` silences the sounds of `transition { sfx }`. No sound is ever added by itself; `cue` always plays |
| `genre` | `tutorial`, `ad`, `documentary`… | The kind of film: its loudness, its number of sounds, its music under the voice ([son-genres.md](son-genres.md)). `loudness` wins |
| `captions` | `true`, `false` | Subtitles of the voice |
| `defaultTransition` | `{ type dissolve, duration 0.4 }` | The transition when a scene says nothing about it |

The simplest for a film with voice and music: mix the two beforehand, and give the result as `audioTrack`.

## Files

- `asset street image ./medias/street.jpg`; types `image`, `video`, `audio`, `model`. Read as `$assets.street`.
- `data sales ./donnees/sales.json`. Read as `$data.sales.paris.0`. A transcription of the voice goes here: `$voice.budget` gives the second when this word is said, `"$voice.budget#2"` the second time.

## A scene

`scene <id> "<title>" <duration> { … }`: 20 s at most; under 1.5 s without a voice, a simple warning: good for fast editing. Inside:

- `narrationMode`: `silent` without a voice.
- `cue 1.2s sub-seismic-impact { volume -6dB, pitch 0.9 }`: a strong moment with a built-in name, atelier sound id (English canonical or legacy French), or `./path`. Always plays.
- `transition { type cut, duration 0 }`: `cut`, `dissolve`, `fadeblack`, `circleopen`, `zoomin`. Non-`cut` transition durations (such as `dissolve`) are clamped to `[0.2, 0.6]` s (default `0.4` s) by `transitionSec` in `packages/artistique/src/son.ts`.
- **One** of the three: `layer`s, `use` and `props`, or `customHtmlRef ./scene.html` (a full page, [page.md](page.md)).

A scene lasts a whole number of pictures: at 60 pictures per second, a duration set on the music is rounded to the sixtieth (1.875 s → 1.883333 s), and the next one makes up the gap.

## A layer

`layer <what> { … }`, where what is an item of the atelier, `./file.tsx`, `image`, `video`, `background`, `scene-3d` or `scene-hdr`. `place`, `margin`, `style`, `from` and `to` belong to the layer; everything else goes to the component.

| Setting of the layer | Values |
| --- | --- |
| `place` | `center`, `top`, `bottom`, `left`, `right`, `top-left`, `top-right`, `bottom-left`, `bottom-right`. Without it, the component fills the picture |
| `margin` | the space to the edge, in pixels (110 by default) |
| `from`, `to` | the seconds of the scene between which it is shown |
| `style` | CSS |

| Built-in layer | Its settings |
| --- | --- |
| `image` | `src`, `focus` (the point kept visible, `50% 50%`), `zoom` (0.08 is slow) |
| `video` | `src`, `start` (the second of the video to start from), `focus`, `zoom` |
| `background` | `color`, `toColor` (for a gradient), `angle` |
| `scene-3d`, `scene-hdr` | [scene-3d.md](scene-3d.md), [scene-hdr.md](scene-hdr.md) |
| `text` | pure-Rust `ms-2d` text layer: `content`, `x`, `y`, `size`, `color`, `weight`, `font`, `align`, `opacity`, `scale`, `rotate`, `maxWidth`, `from`, `to` |
| `shape` | pure-Rust `ms-2d` vector layer: `shape` (`rect`, `circle`, `line`, `path`), `x`, `y`, `width`, `height`, `radius`, `fill`, `stroke`, `strokeWidth`, `points`, `opacity`, `scale`, `rotate`, `from`, `to` |
| `mask` | pure-Rust `ms-2d` clip mask layer: `shape`, `x`, `y`, `width`, `height`, `radius`, `children`, `from`, `to` |

Each component receives, besides its settings:

| Name | What it is |
| --- | --- |
| `t` / `time` | the second of the scene |
| `duration` | the duration of the scene (legacy alias `duree`) |
| `film` | the second of the whole film: for what crosses several scenes |
| `beat` | the beat of the film, if `bpm` is given: `beat % 1` is 0 on the hit (legacy alias `temps`) |
| `project`, `anchors` | only inside a scene with `scene-3d`/`scene-hdr`: `project([x, y, z])` -> `{ x, y, px, py, depth, visible }`, and named object positions |

## Render

`project_render`: `draft` (small, fast), `preview` (medium), `production` (the real one). `project_share` then makes a light copy to send, 10 MB if you say nothing. `project_export` makes a looping GIF, an MP4 under a size, or a zip of the whole project.
