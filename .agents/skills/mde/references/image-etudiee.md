# A picture taken apart: animate it without drawing it again

The person gives a still picture and wants it analysed, scanned, taken to pieces, brought to life. Their picture stays theirs: every pixel of the subject comes from it. You draw around, over and through.

## 1. Study it in two calls

1. `study_picture` with `path`, and `subject` if the subject is easy to frame. The answer is a sheet: on the left the picture ruled ten by ten, in the middle the subject alone, on the right the mesh.
2. **Read the places on the ruled picture**, then call again with what you read: `face`, `joints` (a person: `head`, `neck`, `pelvis`, then `shoulder`, `elbow`, `wrist`, `hip`, `knee`, `ankle` with `_l` or `_r`), and `features`, the four to six details worth showing.

Look at the middle picture before going on. A piece missing: a point in `keep`. A piece of the background taken: a point in `leave`. The subject cut at its edge: a wider `subject`. A real person is never made to look different from their picture.

## 2. What is there

In `medias/<name>/`: `sujet.png` (the real pixels, clear around), `silhouette.png` and `traits.png` (white shapes, to use as masks and tint), `fond.png` (the background, the hole filled roughly: fine behind the subject or blurred, not alone), `detail-*.png`, and `etude.json`:

| Name | What it gives |
| --- | --- |
| `outlines` | the outline as points: a line that draws itself, a glow |
| `mesh` | `points` and `triangles`: a wireframe that arrives from top to bottom |
| `skeleton` | `joints`, `bones`, `angles` in degrees |
| `palette` | `hex`, `percent`, and `at`: a swatch leaves from the place that has its colour |
| `features`, `face` | the areas read by you |
| `quiet` | the emptiest areas, the best first: where a panel goes |

Everything goes from 0 to 1 from the top left of the picture.

## 3. Draw

```json
"imports": { "data": { "etude": "./medias/affiche/etude.json" }, "assets": { "photo": { "type": "image", "src": "./medias/affiche.jpg" }, "sujet": { "type": "image", "src": "./medias/affiche/sujet.png" } } }
```

- **One measure for all.** Write one function that turns a place of the picture into a place of the screen, and use it for the picture, the masks, the mesh and the labels. A picture wider than the frame needs `maxWidth: "none"`, otherwise it is squeezed and nothing falls into place.
- **The format of the picture.** Take the format closest to it: almost nothing is cropped.
- **One continuous film in several scenes.** The same component in each scene, driven by `film` (the second of the whole film): each stage keeps its block on the timeline, and nothing jumps between them.
- **A flat silhouette:** a `div` with `maskImage: url(silhouette)` and a colour. A scan: `clipPath` on both layers at the same height.
- **No text over the face.** Check against `face`, also while the camera is close.
- **A line to a label** starts on the detail and stops before the words, never through them.
- A device, a counter, a code: `MONO` of the item `polices`.
- **A loop:** the last pictures break up into the first one (strips of the picture at second 0, more and more of them). Look at it with `around` on the last scene.

A number shown as measured is measured: colours, shares and angles come from the study. A score that belongs to the staging (confidence, match) stays a game, and you say so to the person.

## 4. Take it out

Render in `production`, then `project_export`: `gif` (`width`, `fps`: 15 is enough), then `mp4`. Look at one picture of each stage in the finished video, not only in the preview.
