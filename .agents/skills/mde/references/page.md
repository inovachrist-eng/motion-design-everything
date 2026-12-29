# The custom page

A `custom-tailwind` scene whose picture is an HTML page, drawn to the exact second. To choose for a silent film, a graduated scale, code, a page tour, a precise diagram.

## The project

```json
{
  "$schema": "mde/v5", "schemaVersion": "5.0.0", "title": "Sales 2026",
  "direction": { "format": "16:9", "theme": "light-editorial", "fps": 30, "syncMode": "fixed", "voiceSource": "silent", "captions": false, "hideFooter": true, "sfx": false },
  "imports": {
    "data": { "ventes": "./ventes.json" },
    "assets": { "boutique": { "type": "image", "src": "./medias/boutique.jpg" } }
  },
  "scenes": [{ "id": "ventes", "layout": "custom-tailwind", "title": "Sales 2026", "narrationMode": "silent",
    "durationSec": 12, "cues": [{ "atSec": 1 }, { "atSec": 4.5 }, { "atSec": 8 }], "customHtmlRef": "./scene.html" }]
}
```

- **With a voice:** `"syncMode": "audioTrack", "voiceSource": "audioTrack", "audioTrack": "./voix.wav"`, the duration of the scene equal to that of the voice, the spoken text in `voiceover`, and the transcription in `imports.data`.
- `cues`: the seconds when something changes. The validator uses them to spot a frozen film.
- 20 s per scene at most. Beyond that, cut into two scenes with `"transition": { "type": "cut", "duration": 0 }`.
- Two scenes can use the same page: `MDE.startSec` says where the scene starts in the film. Drawing with `t + MDE.startSec` makes the cut invisible.

## What the page receives: `window.MDE`

| Name | Role |
| --- | --- |
| `MDE.data.ventes` | The imported JSON. **Never copy a number by hand.** |
| `MDE.media.boutique` | The imported image, to put in `src` or `background` |
| `MDE.play(canvas, MDE.media.atelier, s)` | Draws second `s` of an imported video (`"type": "video"`, 20 s at most) in a `<canvas>`. The engine waits for the picture. Asking for a second outside the video stops the render |
| `MDE.words`, `MDE.at('budget', 1)` | The words of the voice; the second of the scene when a word is said, first time |
| `MDE.startSec`, `MDE.durationSec` | Start of the scene in the film, and its duration |
| `MDE.onTime((t) => …)` | Draws the picture of second `t` |
| `MDE.seg(t, start, duration)` | From 0 to 1, even |
| `MDE.enter(t, start, duration)` | From 0 to 1, gentle arrival: for what appears |
| `MDE.move(t, start, duration)` | From 0 to 1, gentle at both ends: for what moves across |
| `MDE.lerp(a, b, x)`, `MDE.clamp(x)` | Mix and bounds |

An error in the page stops the render and gives the faulty second.

## Rules of the page

1. A container `position:fixed; inset:0; width:1920px; height:1080px; overflow:hidden` (1080 × 1920 in vertical). Without it, the page is reduced to a central column.
2. **The picture depends only on `t`.** No `requestAnimationFrame`, `setTimeout`, CSS transition, `Math.random` or date.
3. All the times in a single object at the top of the script: `const T = { titre: 0.2, courbe: 1, total: 8 }`.
4. Positions computed from the data by a single scale function; the labels follow their point.
5. Move with `transform` or the SVG attributes, a single element per thing that moves: the point that becomes a bar is the same object.
6. Nothing comes from the Internet: system fonts (`Segoe UI`, `Bahnschrift`, `Cascadia Code`) or files of the project.
7. Width of a text: measure it (`getBBox`, `getBoundingClientRect`), do not guess it.

## Recipes that worked well

- **Filmed story:** a real full-frame video per sentence (`MDE.play`), a slow zoom, a dark gradient under the text, a single big word. A drawn object crosses the shots and links the story. Example: `entrainement/2/v8`.
- **Year in the picture:** a black layer with white text in `mix-blend-mode: multiply` shows the video inside the digits, then the camera goes through a digit.
- **Timeline to scale:** `x = lerp(left, right, (year - min) / (max - min))`, discreet tick marks. A large gap between two dates is shown: the camera travels through it.
- **Curve then detail:** the last point grows into a column, the column splits, the pieces go to their place.
- **Code before then after:** one `span` per piece. What exists on both sides moves, the rest fades or is written. 44 px at least.
- **Tour of a web page:** the whole capture on a plane in `perspective`, the camera travels and stops 1.5 s on each subject, close enough to read.
- **Loop:** the same cards stay on screen, only their state changes at the pace of the voice.
- **A single photo:** it fills the frame, a slow movement goes towards the subject, the text sits on a calm area.
