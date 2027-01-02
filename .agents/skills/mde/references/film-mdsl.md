# film.mdsl: how a film is written

`film.mdsl` is the only source of a film, compiled by Motion Studio. Keywords, settings, and values are English (`scene`, `layer`, `object`, `let`, `for`, `ground`, `material`, `lacquer`; see [settings.md](settings.md)). **JSON is refused** (quoted keys/colons error with line). `film.json` is generated internally: never write or read it.

Generated references: keywords/enums in [ref-mdsl.md](ref-mdsl.md); WGSL shader signatures in [ref-wgsl.md](ref-wgsl.md). `0.7.8`: `direction.stylePreset` (`mots_cles`, `editorial`, `podcast`, `annonce`, `cinetique`, `karaoke`), `layer text-overlay`, `layer scene-layout`, and procedural SFX cues (`pop`, `tic`, `boum`, `souffle`, `basse`, `impact`, `ding`, `declic`) are supported.

## Start here

Copy this film and modify it; it compiles as written.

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

Ten rules prevent most errors:

1. **Quote text with spaces**: `text "Hello everyone"` (unquoted becomes a two-word list with a warning).
2. **English only**: keywords (`layer`, `object`, `keyframe`, `light`, `swarm`, `waypoint`), settings, and values (`lacquer`, `bottom-left`, `evening`). French names error with the English replacement.
3. **Scene header**: `scene <id> "<title>" <duration> {`.
4. **One setting per line, or comma-separated**: `{ position 0 5 0, ease launch }`.
5. **Space-separated numbers form a list**: `position 0 1.6 7` is `[0, 1.6, 7]`.
6. **Read names with `$`**: `let accent = #ff4d12`, then `color $accent`; inside `for i in 0..3`, use `$i`.
7. **Parentheses evaluate at compile time**: `($i * 0.5s)`. Per-frame expressions with `t` stay quoted: `"sin(t * 3.) * 40."`.
8. **Match every `{` with `}`**, and specify each key once per block.
9. **Declare component props with `extern`**: `extern ./title.tsx { text: text, color: color = #ffffff }` ([film-mdsl-safety.md](film-mdsl-safety.md)).
10. **Never write `film.promises.mdsl`**: it holds the user's promises. Change the film instead.

`project_write` reports errors with line, column, `aide :` fix, and `rules` summary. Blocking render issues appear under `at` (`film.mdsl:9 DUPLICATE_VOICEOVER`).

## Lines, not braces

```mdsl
mde 5
title "Sales 2026"
direction { format 16:9, fps 30, syncMode fixed, voiceSource silent, captions false, sfx false }
asset street image ./medias/street.jpg  // $assets.street
data sales ./donnees/sales.json         // $data.sales

scene street "The street" 5s {
  narrationMode silent
  cue 1.2s pop-card
  transition { type cut, duration 0 }
  layer image { src $assets.street, zoom 0.08 }
  layer ./big-number.tsx { place bottom-left, value $data.sales.total, unit sales }
  layer ./sign.tsx { from 1.2s, color #e8b04a }
}
```

- Bare words need no quotes (`studio`, `#ff4d12`, `./title.tsx`, `16:9`); quote numeric-looking strings (`"12"`). Literals: `true`, `false`, `null`.
- `{ a 1, b 2 }` works inline or multi-line. Use `[a, b]` for single-element or nested lists.
- On a `layer`, `place`, `margin`, `style`, `from`, `to` belong to the layer; other keys pass as `props` (or nest inside `props { … }`).
- **Native 2D (`ms-2d`)**: pure declarative layers support `group` (nested transforms), `split` (`word`/`char`), `staggerSec` (per-child/token delay), `cornerRadius`, SVG path `d`, and `anim` easing tracks (`linear`, `ease-in`, `ease-out`, `ease-in-out`, `spring`, `cubic-bezier(...)`).

## Code inside the film

Reference files (`./sign.tsx`, `customHtmlRef ./scene.html`, `code ./creature.wgsl`), or inline code inside backtick fences (closing fence indentation is stripped from every line):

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

Inline: `` code `fn shape(…) { … }` ``. Use canonical English WGSL symbols: `fn shape`, `fn shade` (returns `vec2f(color_mix, brightness)`), `TAU`, `hash3(a: u32, b: u32)` ([ref-wgsl.md](ref-wgsl.md)). Text containing backticks uses longer fences. The compiler passes code verbatim; WGSL is checked before render with exact line errors.

## 3D scenes & units

Inside `layer scene-3d` or `layer scene-hdr`: `object <shape> { … }`, `swarm <kind> { … }`, `light { … }`, `waypoint <sec> { … }` (for `route`), and `keyframe <sec> { … }` inside objects or swarms (example above).

Units: `s`, `ms`, `min` → seconds; `m`, `cm`, `mm` → metres (`20cm` = `0.2`); `deg`, `rad` → degrees. Mismatched units (e.g. `durationSec 4m`) error.

## Say it once

- `let accent = #ff4d12` → `$accent` (values or blocks; `$name.field`).
- `default scene { narrationMode silent }` applies defaults; its `layer`s append after every scene's layers. `default layer ./title.tsx { color white }` sets default props.
- `template title(text: text, color: color = #ffffff) { layer ./title.tsx { text $text, color $color } }`, called with `include title { text Hello }` (scenes, layers, objects, or keys). See [film-mdsl-safety.md](film-mdsl-safety.md).
- `for i in 0..12 { … }`, `for a in [45, 135] { … }`, `if $flag { … } else { … }`.
- `match $style { neon { … } paper|cardboard { … } _ { … } }` (or inline: `color match $style { neon #19c8ee, _ #ffffff }`). Without `_`, unmatched values error with valid cases.
- Spread: `view { ..$camera, position 0 2 8 }` (local keys override).
- `import ./common.mdsl` loads `let`, `template`, and `extern` definitions.

## Calculations

Compile-time inside `(...)`: `($i * 0.5s)`, `("shot-" + $i)`, `(0.93 * sin($angle))`, `min`, `max`, `abs`, `sqrt`, `round`, `floor`, `ceil`, `pow`, `clamp`, `pi`, `== != < >` (angles in degrees). Runtime formulas with `t` or `i` stay quoted: `"sin(t * 3.) * 40."`.

## Errors & commands

Errors are batched with location, fix, and `rules`:

```text
film.mdsl:3:30: error [unknown-name] $titl is not defined
 help: did you mean "$title"
```

Duplicate keys and unknown `direction` settings error with the nearest valid name. Via MCP: `project_write` compiles `film.mdsl` and returns diagnostics. CLI: `cargo build --release -p ms-mde-lang`, `target/release/mde-lang check film.mdsl`, `mde-lang explain <code> --lang en`.
