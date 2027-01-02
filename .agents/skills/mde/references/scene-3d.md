# A scene in real 3D, written in `film.mdsl`

`scene-3d` is drawn by the 3D engine of Motion Studio: shadows, reflections, haze, crowd, in about 40 ms per picture on a small PC. No code. Titles and drawings are laid on top, in the next layers.

```mdsl
scene salle 6s {
  narrationMode silent
  layer scene-3d {
    location temple
    time evening
    camera forward
  }
  layer ./titre.tsx {
    text "The hall of a hundred columns"
  }
}
```

It works in a film made of layers (`mde/v5`, the one of [film.md](film.md)), not in the voiced film `mde/v9`. It goes alone in the first layer, without `place`, `from` or `to`. An error is refused before the render, with the possible names.

## Start from a place, then make it yours

`location`: `desert`, `temple`, `pyramids`, `statue`, `city`, `mountains`, `sea`, `studio`, `village`, `forest`.

A place as it comes is everyone's setting. Change at least the time of day, the camera and one thing placed in it, the one the sentence talks about. Without `location`, the scene starts empty: `ground` and `objects` fill it, and the camera places itself to see everything.

| Setting | Values |
| --- | --- |
| `time` | `dawn` (dawn), `day` (day), `evening` (evening), `night` (night) |
| `ground` | `studio`, `polished`, `sand`, `dunes`, `hills`, `mountains`, `grass`, `snow`, `paving`, `street`, `earth`, `none` |
| `water` | height of the water in metres |
| `camera` | `forward`, `back`, `turn`, `rise`, `track`, `orbit`, `still`; `strength` from 0 to 3 |
| `framing` | `wide`, `medium`, `close` |
| `view` | `{ position [x, y, z], lookAt [x, y, z], focal 1.6 }` |
| `route` | waypoints: `[{ at 0, position […], lookAt […] }, { at 4, … }]`, or one `waypoint 0s { … }` per point |
| `sun` | `{ side -40, height 15, color #ffb070, strength 1 }` |
| `sky` | `{ top #…, horizon #…, ambient 0.6 }` |
| `lights` | up to 4 lamps: `{ "position", "color", "strength", "flicker" }`; the first one casts shadows |
| `haze`, `clouds`, `shine` | haze, 1 is that of the place; clouds from 0 to 1; halo of the lights |
| `grain`, `vignette` | the grain and the shadow of the edges, already there: 1 by default, 0 removes them. No `finish` layer on top: it would have the page photographed at every picture |
| `atmosphere` | `snow`, `dust`, `embers`, `rain` |
| `focus` | `{ point [x, y, z], blur 1 }`: blurred in front and behind |
| `people` | how many people, in a place that has some |
| `color`, `image` | for the `studio` |
| `background`, `swarms`, `motionBlur`, `reflections` | a plain background, points and lines of light, the blur of what moves, studio lighting: [scene-hdr.md](scene-hdr.md) |
| `maskBehind`, `shutterAngle` | 2D-over-3D depth-matte threshold (`mask_behind`); motion-blur shutter `0..=360` deg (`0` off, overrides legacy `motionBlur`) |

Metres: x to the right, y up, z towards the person watching. A person is 1.75 tall.

## The objects

```mdsl
object statue { size 6, position [0, 0, -4], material granite }
object [person, woman] {
  size 1.75
  walk [0.8, 0]
  repeat { count 12, area [9, 5], size [0.92, 1.08] }
}
object { file $assets.vase, size 0.6, position [2, 0, 1] }
object photo { image $assets.rue, size [3, 2, 0.05], position [-3, 1.5, 0], rotate 20 }
```

- **Shapes**: `box`, `sphere`, `cylinder`, `cone`, `torus`, `plinth`, `photo`, `screen`, `pyramid`, `smooth-pyramid`, `obelisk`, `column`, `portico`, `wall`, `stairs`, `statue`, `person`, `woman`, `palm`, `tree`, `fir`, `grass`, `rock`, `cliff`, `boat`, `house`, `mud-house`, `building`, `tower`, `streetlight`, `vase`, `fire`, `polygon` (extruded 2D `contour`, optional `holes` and `plane`: `xz` or `xy`).
- **An object up close**, in metal or glass: `profile`, `name` and `follow`, in [scene-hdr.md](scene-hdr.md).
- **A model made elsewhere**: `file`, a `.glb` declared at the top of `film.mdsl` with `asset vase model ./medias/vase.glb`. Check its licence.
- **`size`**: a number is the height; `[width, height, depth]` stretches. `position` is the middle of the bottom of the object, even for a sphere or a `.glb`: to place its centre, subtract half the height. Use `anchor` (`bottom` or `center`) or `pivot [x, y, z]` to control the rotation/scaling origin.
- **`material`**: `plaster`, `matte`, `plastic`, `black`, `sand`, `snow`, `sandstone`, `limestone`, `granite`, `marble`, `gold`, `copper`, `metal`, `rock`, `grey-stone`, `earth`, `water`, `facade`, `mountain`, `image`, `screen`, `linen`, `night`, `turquoise`, `red`, `wood`, `bark`, `leaf`, `grass`, `meadow`, `street`, `polished`, `flame`, `lamp`, `tile`, `paving`, `skin`. Your own: `{ name matte, color #c33, gloss 0.4, reflection 0.2, relief 0.1, glow 0, ior 1.5 }` (`ior` for glass: default `1.5`, clamped `1.0..=2.5`). `color` alone tints the object.
- **Several**: `repeat` with `count` (or `[x, y, z]`), `step` in rows, `area` at random, `circle` in a circle, `corridor` to keep a passage, `seed` for another randomness.
- **Move**: `keyframes` (`[{ at 1, position […], rotate 90, size 1.2 }, …]`, or one `keyframe 1s { … }` each), `spin` (scalar deg/s around Y, or `[rx, ry, rz]` deg/s around all 3 axes), `float`, `walk` (metres per second), `appear`, and `from`, `to` to show only for a while. `"$voice.mot"` aligns a moment on the voice. In a keyframe, `size` is a number or `[x, y, z]` to squash or stretch on one axis.

## Making it beautiful

- **A subject, a foreground, a background.** An object close to the camera, cut by the edge, gives depth more surely than ten objects far away.
- **The sun low** (`height` from 8 to 25) and from the side. It draws the shapes; from above, it flattens them.
- **A human silhouette** gives the scale. Without it, a pyramid is any size you like.
- **A single movement per shot**, slow enough to read. The next shot changes scale or direction.
- Faces are simple: people from afar, from behind, or backlit. Up close, a real photo or a real video.
- A whole film in 3D is tiring. It serves where filming is impossible: a vanished place, the inside of a thing, an impossible journey.
- Text in volume: no. The title goes in a layer, it stays sharp. For pure-Rust 2D overlays without Chromium, `calques_2d` accepts `text`, `shape`, and `mask` layers rendered directly by `ms-2d`.

The rest, light and focal lengths: [volume.md](volume.md). Movements: [camera.md](camera.md). Auto-generated enums and limits: [ref-scene-3d.md](ref-scene-3d.md).
