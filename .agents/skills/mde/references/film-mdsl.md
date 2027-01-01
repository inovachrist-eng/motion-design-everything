# film.mdsl: how a film is written

`film.mdsl` is the film, and its only source: a short text that Motion Studio compiles for its engines. The words of the language are English (`scene`, `layer`, `object`, `let`, `for`…); so are the settings and their values (`ground`, `material`, `lacquer`…), listed in [settings.md](settings.md). **JSON is refused**: keys in quotes or colons are an error, with the line to correct. `film.json` is an internal file the program makes: never write it, never read it.

The language dictionary of every keyword, block, and value enum is auto-generated in [ref-mdsl.md](ref-mdsl.md); custom shader signatures are in [ref-wgsl.md](ref-wgsl.md).

## Start here

Copy this film, then change it. It compiles as it is.

```mdsl
mde 5
title "My film"
direction { format 16:9, fps 30, syncMode fixed, voiceSource silent, captions false, sfx false }

scene opening "Opening" 4s {
  narrationMode silent
  layer scene-3d {
    ground studio
    view { position 0 1.6 7, lookAt 0 1.3 0 }
    object sphere {
      material lacquer
      keyframe 0s { position 0 5 0 }
      keyframe 600ms { position 0 0 0, ease launch }
    }
  }
  layer ./title.tsx { from 0.8s, text "Hello everyone" }
}
```

Ten rules avoid nearly every error:

1. **A text with spaces goes in quotes**: `text "Hello everyone"`. Without quotes, `text Hello everyone` is a list of two words, and a warning says so.
2. **Everything is English**: the words (`layer`, `object`, `keyframe`, `light`, `swarm`, `waypoint`), the settings (`ground`, `material`, `color`, `from`, `to`) and their values (`lacquer`, `bottom-left`, `evening`). A French name, such as `objet`, `matiere` or `fond`, is an error that gives the English word.
3. **A scene is `scene <id> "<title>" <duration>`**: `scene opening "Opening" 4s {`.
4. **One setting per line, or separated by commas**: `{ position 0 5 0, ease launch }`.
5. **Several numbers make a list**: `position 0 1.6 7` is `[0, 1.6, 7]`.
6. **A name is read with `$`**: `let accent = #ff4d12`, then `color $accent`. Inside a `for i in 0..3`, write `$i`.
7. **Parentheses are computed before the render**: `($i * 0.5s)`. A formula with `t` that changes at each picture stays a text: `"sin(t * 3.) * 40."`.
8. **Every `{` closes with `}`**, and a key appears once per block.
9. **Describe a component file before using it**: `extern ./title.tsx { text: text, color: color = #ffffff }` ([film-mdsl-safety.md](film-mdsl-safety.md)). Then a misspelt or missing prop stops at its line.
10. **Never write `film.promises.mdsl`**: it holds the promises of the person. If one is not kept, change the film.

When `project_write` answers with errors, each one gives the line, the column and the fix after `aide :`, and `rules` gives the rule of each kind of error. Correct these lines only, then write again. When the film compiles but the render would refuse it, `at` gives the lines of `film.mdsl` to correct (`film.mdsl:9 DUPLICATE_VOICEOVER`).

## Lines, not braces

One setting per line: the key, then its value. Several values make a list. `//` starts a comment.

```mdsl
mde 5                                   // the version of the format
title "Sales 2026"
direction { format 16:9, fps 30, syncMode fixed, voiceSource silent, captions false, sfx false }
asset street image ./medias/street.jpg  // read as $assets.street
data sales ./donnees/sales.json         // read as $data.sales

scene street "The street" 5s {         // id, title, durationSec
  narrationMode silent
  cue 1.2s pop-card                     // a strong moment, its sound
  transition { type cut, duration 0 }
  layer image { src $assets.street, zoom 0.08 }
  layer ./big-number.tsx { place bottom-left, value $data.sales.total, unit sales }
  layer ./sign.tsx { from 1.2s, color #e8b04a }
}
```

- A word needs no quotes: `studio`, `#ff4d12`, `./title.tsx`, `16:9`. Quotes for a text with spaces: `"The street"`.
- `true`, `false`, `null`. A word that must stay text although it looks like a number goes in quotes: `"12"`.
- `{ a 1, b 2 }` on one line, or one setting per line. `[a, b]` for a list of one element or a list of lists.
- In a `layer`, `place`, `margin`, `style`, `from`, `to` belong to the layer; everything else goes to its `props`. A prop with one of these names goes in `props { … }`.

## Code inside the film

A film can hold a component file (`layer ./sign.tsx { … }`), a full page (`customHtmlRef ./scene.html`, or `customHtml`), a shape or a light in WGSL (`code ./creature.wgsl`, or the code itself), CSS (`style`), the code a component shows on screen. A file is named by its path; code written in the film goes between backquotes and is kept exactly:

````mdsl
swarm lines {
  code ```
    fn shape(k: f32, s: f32, t: f32) -> vec3f {
      return vec3f(cos(s * TAU), (k - .5) * .4, sin(s * TAU));
    }
    fn shade(k: f32, s: f32, t: f32) -> vec2f {
      let h = hash3(u32(k * 65536.), u32(s * 65536.));
      return vec2f(h.x, 0.4 + 0.6 * h.y);
    }
    ```
}
````

- The opening backquotes end their line, the closing ones stand alone on theirs. The indentation of the closing line is removed from every line, so the code follows the indentation of the film.
- On one line: `` code `fn shape(…) { … }` ``. Prefer canonical English WGSL names: `fn shape`, `fn shade` (returning `vec2f(color_mix, brightness)`), `TAU`, and `hash3(a: u32, b: u32)` (see [ref-wgsl.md](ref-wgsl.md)). A text that holds backquotes, such as JavaScript, opens and closes with more of them than it holds: ```` ``let s = `a`;`` ````.
- The language never runs this code: it passes it to the engine as text. The engine checks WGSL before the render and gives the faulty line.

## 3D scenes

Inside `layer scene-3d` or `layer scene-hdr`: `object <shape> { … }`, `swarm <kind> { … }`, `light { … }`, `waypoint <second> { … }` (one point of `route`). Inside an `object` or a `swarm`: `keyframe <second> { … }`.

```mdsl
layer scene-3d {
  ground studio
  view { position 0 1.6 7, lookAt 0 1.3 0 }
  object sphere {
    material lacquer
    keyframe 0s { position 0 5 0 }
    keyframe 600ms { position 0 0 0, ease launch }
  }
}
```

## Units

`s`, `ms`, `min` become seconds; `m`, `cm`, `mm` metres; `deg`, `rad` degrees. `20cm` is `0.2`. A unit that does not fit the setting (`durationSec 4m`) is reported.

## Say it once

- `let accent = #ff4d12`, then `$accent`. A name holds any value, a block too; `$name.field` reads inside it.
- `default scene { narrationMode silent }`: what every scene does not say. Its `layer`s are added after those of each scene: a title present in the whole film is written once. `default layer ./title.tsx { color white }` does the same for the props of a layer.
- `template title(text: text, color: color = #ffffff) { layer ./title.tsx { text $text, color $color } }`, then `include title { text Hello }` wherever a `layer` could be written. A model can hold scenes, layers, objects or keys. Types, `extern` and the promises of the person: [film-mdsl-safety.md](film-mdsl-safety.md).
- `for i in 0..12 { … }` (0 to 11), `for angle in [45, 135] { … }`.
- `if $exploded { … } else { … }`.
- `match $style { neon { … } paper|cardboard { … } _ { … } }`: one case is read. In a value: `color match $style { neon #19c8ee, _ #ffffff }`. `_` takes every other value; without it, a value with no case is an error that lists the cases.
- `view { ..$camera, position 0 2 8 }`: the settings of the block `$camera`, and the keys written in the block win, wherever `..$camera` stands.
- `import ./common.mdsl`: the `let`, `template` and `extern` of another file of the project.

## Calculations

Between parentheses, done before the render: `($i * 0.5s)`, `("shot-" + $i)`, `(0.93 * sin($angle))`, `min`, `max`, `abs`, `sqrt`, `round`, `floor`, `ceil`, `pow`, `clamp`, `pi`, `== != < >`. Angles are in degrees. A formula the engine computes at each picture, with `t` or `i`, stays a text in quotes: `"sin(t * 3.) * 40."`.

## Errors

Every error comes at once, with its line and what to write instead:

```text
film.mdsl:3:30: error [unknown-name] $titl is not defined
 help: did you mean "$title"
```

A key given twice in the same block is an error, not a silent replacement. So is a setting of `direction` that no engine reads (`images 30` instead of `fps 30`): the error gives the nearest one. With `project_write`, each kind of error also comes with its rule and a correct example, under `rules`. From the repository, `mde-lang explain <code> --lang en` gives the same: `mde-lang explain type`, `mde-lang explain unknown-prop`.

## Commands

Through the MCP, `project_write` with `film.mdsl` compiles it and answers with the errors. From the repository: `cargo build --release -p ms-mde-lang`, then `target/release/mde-lang check film.mdsl` gives the errors.
