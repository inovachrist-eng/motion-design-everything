# Camera, depth and 3D

Move the camera when "it moves because…" has an answer: discover, get closer, link two ideas, reveal the scale. Otherwise, leave it alone and make the subject move.

## Choosing the depth

| What must be shown | Take |
| --- | --- |
| A place, a photo, a mood | `plans-en-profondeur` (atelier): three layers, the background is a real image. The first choice |
| A desert, a temple, a city, the sea, a product studio | `monde-3d` (atelier): place, time of day and movement in one line |
| Several things to present | `cartes-en-orbite` (atelier) |
| An object that illustrates a word, in a long voiced documentary | The solid objects: [format.md](format.md) |
| A volume, a scale, a journey without a cut between ideas | `spatial-world`, below |

A film entirely in 3D is tiring: keep it for one or two scenes, and come back to the real world.

Light, matter, characters: [volume.md](volume.md).

## The 3D world

A scene with `"layout": "spatial-world"` and `content`, in place of `layers`:

```json
{ "id": "monde", "layout": "spatial-world", "title": "The city", "narrationMode": "silent", "durationSec": 8,
  "transition": { "type": "cut", "duration": 0 }, "cues": [{ "atSec": 1.5 }, { "atSec": 3.5 }, { "atSec": 5.5 }],
  "content": {
    "zones": [{ "key": "z1", "kind": "tower-duel", "startSec": 0, "endSec": 8, "fogHex": "#14252f", "zenithHex": "#0b1620", "horizonHex": "#2b4a5a", "accentHex": "#e8501f" }],
    "cameraWaypoints": [
      { "atSec": 0, "eye": [0, 300, 1500], "target": [0, 240, -300], "fovDeg": 50 },
      { "atSec": 4, "eye": [-520, 340, 560], "target": [0, 230, -300], "fovDeg": 48, "rollDeg": -2 },
      { "atSec": 8, "eye": [620, 420, 260], "target": [260, 420, -900], "fovDeg": 50 }],
    "meshes": [
      { "key": "arche", "type": "portal-arch", "position": [0, 0, 0], "enterSec": 0, "colorHex": "#e8904a" },
      { "key": "tour", "type": "monolith-tower", "position": [260, 0, -520], "enterSec": 0.9, "width": 150, "depth": 150, "height": 460, "dropFromY": 700 }],
    "callouts": [{ "key": "n", "position": [260, 660, -520], "enterSec": 6.4, "exitSec": 8, "headline": "460", "subline": "sales", "size": "hero", "surface": "bare-dark" }] } }
```

- **Axes:** `[x, y, z]`, x to the right, y up, the ground at 0; the camera starts from positive z and moves towards negative z.
- **Camera:** `eye` where it is, `target` what it looks at, `fovDeg` the width of view (42 to 55), `rollDeg` the tilt (3 at most). MDE draws a smooth curve between the points: three or four are enough for 8 s. `focusDist` and `aperture` blur the photos placed elsewhere.
- **Shapes (`type`):** `portal-arch`, `monolith-tower` (`width`, `depth`, `height`, `dropFromY`), `balance-beam-3d` (`beamLength`, `tiltDeg`), `ribbon-curve-3d` (`points`), `audio-spectrum-3d`, `torus-ring-3d` (`radius`, `segments`: `frac`, `colorHex`, `extrudeY`), `circuit-loop-3d`, `pyramid-3d` (`cohorts`), `diverging-bridge-3d` (`posValue`, `negValue`), `chronicle-corridor-3d` (`stelaeCount`).
- **Also:** `plates` (photos in space: `src`, `position`, `enterSec`, `exitSec`), `shockwaves` (`atSec`, `center`).
- A `callout` always stays in the frame: if it touches its object, raise `target`, not the text.
- A height that shows a number is proportional to it. Here, the numbers are written in the scene: copy them with care.

## Look

Preview at each waypoint **and between two**: that is where the camera goes through an object or loses the subject. Fix `eye` first, `target` next. At each stop, a single subject, much larger than the rest.

## Elsewhere

Ready-made layouts: `cameraMove` (`zoom-in`, `zoom-out`, `pan-left`, `pan-right`, `pan-up`, `pan-down`) is an entrance, and the cue action `camera-punch` stresses a word. Long documentaries: the camera travels by itself from one idea to the next.
