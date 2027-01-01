# Light, points and lines, without writing a shader

- `scene-hdr`: halo, motion blur and lens blur built in. Never write your own WebGL engine; use `code` for a custom shape.

```mdsl
scene naissance 6s {
  narrationMode silent
  layer scene-hdr {
    background [#06222c, #010406]
    focus { point [0, 0, 0], blur 0.5 }
    swarm points {
      shape [cloud, jellyfish]
      count 120000
      color [#7fe9e0, #2fa6c8]
      shine 1.4
      drift 0.01
      keyframe 1s { shape cloud }
      keyframe 3.5s { shape jellyfish }
      keyframe 5s { disorder 0, shine 1.4 }
      keyframe 6s { disorder 2.5, shine 0, ease launch }
    }
    swarm lines {
      shape flow
      count 120
      color [#0aa6d8, #d8fbff]
      shine 0.6
      scale 2
      pulse 0.3
      trail 0
      keyframe 2s { trail 1 }
    }
    waypoint 0s { position [0, 0.4, 5], lookAt [0, 0, 0] }
    waypoint 6s { position [1.5, 0, 3.2], lookAt [0, 0, 0] }
  }
  layer ./titre.tsx {
    from 4
  }
}
```

Alone in the first layer. The words are laid in the next layers. All the settings of [scene-3d.md](scene-3d.md) work too: `view`, `route`, `camera`, `lights`, `objects` (boxes, metal, `.glb` models), `haze`, `shine` (the halo). The starting place is called `empty`.

## A swarm (`swarms`)

| Setting | Values |
| --- | --- |
| `kind` | `points`, `lines` (each one a line), `veil` (a surface), `plate` (a stack of engraved glass plates) |
| `shape` | `sphere`, `ring`, `helix`, `plane`, `wave`, `galaxy`, `tunnel`, `cloud`, `cube`, `jellyfish`, `flow`, `circuit`, `ribbon`, `image`, `code`. A list, to go from one to another with `keyframes` |
| `image` | `$assets.logo`: the points settle on its light parts (light on black or transparent). A word, a brand, a silhouette |
| `count`, `segments` | points (20,000, one million at most), lines (400) and segments per line (64), rows of the veil (97) |
| `size` | in metres: 0.004 to 0.02 |
| `color` | one, or two: from the start to the end of the line |
| `shine` | 1 reads well whatever the number (auto-normalized by `masse()` for particle/line density; above 50,000 points it also scales by `sqrt(count / 50000)`); above 1.5 the halo rises |
| `opacity` | 0: light. 1: matter, for a veil lit by `lights` or ink on a light `background` |
| `gloss` | for an opaque veil: 0 matt, 1 metal, which reflects each lamp like a large light box |
| `position`, `rotate`, `spin`, `scale` | a shape fits in a radius of about 1 metre |
| `disorder`, `drift` | scattering in metres; living drift |
| `trail` | part already drawn, from 0 to 1: the head of the line is bright |
| `pulse` | pulses that run along the lines, per second |
| `even` | for lines: 1, all of the same thickness and brightness. A technical drawing; without it, a living tangle |
| `from`, `to` | seconds between which it is there |

`keyframe 2s { shine 0 }` with `shape`, `shine`, `size`, `disorder`, `drift`, `trail`, `scale`, `position`, `rotate`, and `ease` (`smooth`, `linear`, `bounce`, `launch`, `spring`, `bezier(x1,y1,x2,y2)`). A setting reaches each key where it is written.

`params` (≤16 floats → `param(i)`), `data` (`lus` buffer, also exposed as `audio_fft(bin)` when `audio_fft` is supplied), and `// @include "./f.wgsl"` work on `swarm`. `shake 2.3s { strength 0.08, duration 0.35s }`, `speed`/`timeMap`, and `light { follow <name> }` are supported.

`motionBlur` is 0.5, as in cinema. What does not move costs nothing more.

## A shape of your own

`code ./creature.wgsl`, a file of the project, or the text directly. A single function gives the place of each point, line or surface:

```wgsl
fn shape(k: f32, s: f32, t: f32) -> vec3f { // k: which one, from 0 to 1; s: where on it, from 0 to 1; t: second of the scene
  let a = s * TAU; let r = 1. + .2 * sin(a * 5. + t);
  return vec3f(cos(a) * r, (k - .5) * .4, sin(a) * r);
}
```

Ready to use inside: `TAU`, `S(a, b, x)` (smooth passage), `n3(p)` (noise), `hash3(u32(k * 65536.), 1u)`. Full generated signatures: [ref-wgsl.md](ref-wgsl.md). The same function serves the three kinds: points on an almost transparent `veil` give a body. A mistake is reported before the render, with its line.

## A technical plan, a wireframe

- **Plates**: `{ kind plate, count 7, pattern [grid, circles, rays, points], hole [0.64, 0, 0.64, 0], corner 0.34, spread 0.42, opacity 0.8, color [#93b4cc, #19c8ee] }`. Patterns: `grid`, `circles`, `rays`, `points`, `plain`; `pattern` and `hole` repeat from one plate to the next, four at most. They stack on the z axis, half-side of one metre. In `keyframes`: `spread` opens them, `trail` makes them grow from the centre, `sweep` (from -2.4 to 3.6) sweeps a band of light over them.
- **Lines that join**: a shape in pieces with `code` and `even 1`. Each piece can come from elsewhere, then take its place.
- **The light of each line, or of each point**: beside `shape`, a second function, `fn shade(k: f32, s: f32, t: f32) -> vec2f` (alias: `fn light`; legacy French symbols `fn forme`, `fn eclaire`, `TOUR`, and `hasard3` are rejected). The first number goes from the first to the second colour (`< 0` keeps default), the second multiplies the brightness. This is how a wave of light runs through an architecture. A brightness of 0 hides the point: a cloud in disorder can go out in a lens and come out again as a grid.
- A long focal length (`focal` of 2.3, camera at 9 or 12 metres) renders a technical drawing; 1.6 up close distorts it. Lines of 0.0035, background almost black, a very pale grid behind.

## A real object: metal, glass, studio light

The place `empty` lights like a photo studio: large light boxes reflect in the materials. `reflections` sets their strength (1; 0 turns it off) and can also be written in another place; the ground `studio` already has them. `motionBlur` is 0.5 there: `0` for particles sharp to the point. A camera, a bottle, a watch are made in a few lines, without a model:

```mdsl
scene produit 4s {
  narrationMode silent
  layer scene-hdr {
    background [#07090c, #020304, #141a20]
    ground polished
    focus { point [0, 1.1, 0.2], blur 0.4 }
    object { name appareil, position [0, 1.1, 0], rotate [90, 0, 0], grounded false }
    object {
      name objectif
      follow appareil
      keyframe 0s { position [0, 0.9, 0] }
      keyframe 2s { position [0, 0, 0] }
    }
    object profile {
      profile [[0, -0.36], [0.9, -0.36], [1, -0.26], [1, 0.1], [0.94, 0.17], [0, 0.17]]
      squareness 0.78
      rounding 0.035
      material graphite
      follow appareil
    }
    object profile {
      profile [[0.63, 0.1], [0.63, 0.3], [0.6, 0.33], [0.47, 0.3], [0.46, 0.18], [0, 0.18]]
      rounding 0.008
      material brushed
      follow objectif
    }
    object profile {
      profile [[0.44, 0.22], [0.3, 0.3], [0.14, 0.34], [0, 0.35]]
      rounding 0.05
      material glass
      follow objectif
    }
    swarm points {
      shape cloud
      count 400
      size 0.012
      scale 0.05
      position [0, 0.22, 0]
      color #8feaff
      shine 0.8
      follow objectif
    }
    light { position [3.4, 2, 2.2], color #4fd0ff, strength 1.1 }
    waypoint 0s { position [-1.9, 1.7, 4.2], lookAt [0, 1.1, 0] }
    waypoint 4s { position [-0.6, 1.4, 2.6], lookAt [0, 1.1, 0] }
  }
}
```

- **`profile`**: `[radius, height]` bottom-to-top around Y (`squareness` 0..1 extends corners, `rounding` softens edges). On a `follow` chain, `+y`/`-y` rotate opposite on `rx`.
- **Object origin & extrusion**: `anchor` (`bottom` or `center`), `pivot [x, y, z]`, `plane` (`xz` or `xy`), and `holes` for extruded `polygon` contours.
- **Object materials**: `graphite`, `chrome`, `brushed`, `lacquer`, `glass`. `roughness` 0..1 in `{ name chrome, roughness 0.3 }`. `lamp` with `glow` draws a luminous outline.
- **`name` and `follow`**: what follows moves and turns with its parent (swarms and lights too; max **4 lights** per scene, dimmed by `0.25 + 0.75 * night` when `location` is set and not `studio`). Without a `shape`, a named object is an invisible axis.
- A third colour in `background` adds a central glow.
- Small details (groove, ring, graduation in `lines`, logo via `photo`) sell the object.

## Making it beautiful

- One subject, and real depth: a few large blurred points very close to the camera, dust far away.
- Two colours at most, plus a warm one for what must be looked at.
- Leave some black. If everything shines, nothing shines any more: an `shine` of 0.4 to 1 for what surrounds, more than 1.5 for a single thing. A bright colour and too much brightness give white.
- Tight lines become a blot: 200 to 500 can be read, 1,500 cannot.
- The camera moves forward while the shape changes: that is what gives the weight.
