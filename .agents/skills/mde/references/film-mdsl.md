# film.mdsl: the same film, in fewer words

`film.mdsl` is a short text that Motion Studio compiles into `film.json`. The words of the language are English (`scene`, `layer`, `object`, `let`, `for`…); every setting keeps its name from [film-json.md](film-json.md) (`sol`, `objets`, `matiere`…): only the way of writing changes. Any `film.json` is already a valid `film.mdsl`. When a project has `film.mdsl`, write that one: `film.json` is made from it, and a hand edit of `film.json` is refused.

## Start here

Copy this film, then change it. It compiles as it is.

```mde
mde 5
title "Mon film"
direction { format 16:9, fps 30, syncMode fixed, voiceSource silent, captions false, sfx false }

scene ouverture "Ouverture" 4s {
  narrationMode silent
  layer scene-3d {
    sol studio
    vue { position 0 1.6 7, regard 0 1.3 0 }
    object sphere {
      matiere laque
      keyframe 0s { position 0 5 0 }
      keyframe 600ms { position 0 0 0, elan lance }
    }
  }
  layer ./titre.tsx { de 0.8s, texte "Bonjour à tous" }
}
```

Ten rules avoid nearly every error:

1. **A text with spaces goes in quotes**: `texte "Bonjour à tous"`. Without quotes, `texte Bonjour à tous` is a list of three words, and a warning says so.
2. **The words of the language are English**: `layer`, `object`, `keyframe`, `light`, `swarm`, `waypoint`. Never `calque`, `objet` or `cle`: a warning says so. The settings stay as in film.json: `sol`, `matiere`, `couleur`.
3. **A scene is `scene <id> "<title>" <duration>`**: `scene ouverture "Ouverture" 4s {`.
4. **One setting per line, or separated by commas**: `{ position 0 5 0, elan lance }`.
5. **Several numbers make a list**: `position 0 1.6 7` is `[0, 1.6, 7]`.
6. **A name is read with `$`**: `let accent = #ff4d12`, then `couleur $accent`. Inside a `for i in 0..3`, write `$i`.
7. **Parentheses are computed before the render**: `($i * 0.5s)`. A formula with `t` that changes at each picture stays a text: `"sin(t * 3.) * 40."`.
8. **Every `{` closes with `}`**, and a key appears once per block.
9. **Describe a component file before using it**: `extern ./titre.tsx { texte: text, couleur: color = #ffffff }`. Then a misspelt or missing prop stops at its line.
10. **Never write `film.promises.mdsl`**: it holds the promises of the person. If one is not kept, change the film.

When `project_write` answers with errors, each one gives the line, the column and the fix after `aide :`, and `rules` gives the rule of each kind of error. Correct these lines only, then write again.

## Lines, not braces

One setting per line: the key, then its value. Several values make a list. `//` starts a comment.

```mde
mde 5                                   // "$schema": "mde/v5", "schemaVersion": "5.0.0"
title "Les ventes 2026"
direction { format 16:9, fps 30, syncMode fixed, voiceSource silent, captions false, sfx false }
asset rue image ./medias/rue.jpg        // imports.assets.rue
data ventes ./donnees/ventes.json       // imports.data.ventes

scene rue "La rue" 5s {                 // id, title, durationSec
  narrationMode silent
  cue 1.2s pop-card                     // cues: { atSec, sfx }
  transition { type cut, duration 0 }
  layer image { src $assets.rue, zoom 0.08 }
  layer grand-chiffre { place bas-gauche, valeur $data.ventes.total, unite ventes }
  layer ./enseigne.tsx { de 1.2s, couleur #e8b04a }
}
```

- A word needs no quotes: `studio`, `#ff4d12`, `./titre.tsx`, `16:9`. Quotes for a text with spaces: `"La rue"`.
- `true`, `false`, `null`. A word that must stay text although it looks like a number goes in quotes: `"12"`.
- `{ a 1, b 2 }` on one line, or one setting per line. `[a, b]` for a list of one element or a list of lists.
- In a `layer`, `place`, `marge`, `style`, `de`, `a` belong to the layer; everything else goes to its `props`. A prop with one of these names goes in `props { … }`.

## Code inside the film

Everything film.json accepts stays: a component file (`layer ./enseigne.tsx { … }`), a full page (`customHtmlRef ./scene.html`, or `customHtml`), a shape or a light in WGSL (`code ./creature.wgsl`, or the code itself), CSS (`style`), the code a component shows on screen. A file is named by its path; code written in the film goes between backquotes and is kept exactly:

````mde
swarm traits {
  code ```
    fn forme(k: f32, s: f32, t: f32) -> vec3f {
      return vec3f(cos(s * TOUR), (k - .5) * .4, sin(s * TOUR));
    }
    ```
}
````

- The opening backquotes end their line, the closing ones stand alone on theirs. The indentation of the closing line is removed from every line, so the code follows the indentation of the film.
- On one line: `` code `fn forme(…) { … }` ``. A text that holds backquotes, such as JavaScript, opens and closes with more of them than it holds: ```` ``let s = `a`;`` ````.
- The language never runs this code: it passes it to film.json as text. The engine checks WGSL before the render and gives the faulty line.

## 3D scenes

Inside `layer scene-3d` or `layer scene-hdr`: `object <forme> { … }`, `swarm <genre> { … }`, `light { … }`, `waypoint <second> { … }` (one point of `trajet`). Inside an `object` or a `swarm`: `keyframe <second> { … }`.

```mde
layer scene-3d {
  sol studio
  vue { position 0 1.6 7, regard 0 1.3 0 }
  object sphere {
    matiere laque
    keyframe 0s { position 0 5 0 }
    keyframe 600ms { position 0 0 0, elan lance }
  }
}
```

## Units

`s`, `ms`, `min` become seconds; `m`, `cm`, `mm` metres; `deg`, `rad` degrees. `20cm` is written `0.2` in film.json. A unit that does not fit the setting (`durationSec 4m`) is reported.

## Say it once

- `let accent = #ff4d12`, then `$accent`. A name holds any value, a block too; `$nom.champ` reads inside it.
- `default scene { narrationMode silent }`: what every scene does not say. Its `layer`s are added after those of each scene: a title present in the whole film is written once. `default layer ./titre.tsx { couleur blanc }` does the same for the props of a layer.
- `template titre(texte: text, couleur: color = #ffffff) { layer ./titre.tsx { texte $texte, couleur $couleur } }`, then `include titre { texte Bonjour }` wherever a `layer` could be written. A model can hold scenes, layers, objects or keys. Types are optional; see "Say what is accepted".
- `for i in 0..12 { … }` (0 to 11), `for angle in [45, 135] { … }`.
- `if $eclate { … } else { … }`.
- `match $style { neon { … } papier|carton { … } _ { … } }`: one case is read. In a value: `couleur match $style { neon #19c8ee, _ #ffffff }`. `_` takes every other value; without it, a value with no case is an error that lists the cases.
- `vue { ..$camera, position 0 2 8 }`: the settings of the block `$camera`, and the keys written in the block win, wherever `..$camera` stands.
- `import ./commun.mdsl`: the `let`, `template` and `extern` of another file of the project.

## Say what is accepted

Write these first: then a mistake stops at the line that makes it, before the render.

```mde
extern ./titre.tsx { texte: text, couleur: color = #ffffff, taille: number 40..200 = 120 }

template carte(titre: text, duree: time 1s..8s = 3s, ton: neon|papier = neon) {
  layer ./titre.tsx { texte $titre, couleur match $ton { neon #19c8ee, papier #333333 } }
}
```

- **`extern`** describes a component file: every `layer ./titre.tsx` of the film then gets only these props, of these types, and each prop without `=` is required. A new prop is added to the `extern` first. Only props are checked: `place`, `marge`, `style`, `de`, `a` belong to the layer.
- **Types**: `text`, `number`, `time`, `length`, `angle` (each can take a range, `number 40..200`, `time 0.5s..8s`), `color`, `bool`, `list`, `block`, `path`, `any`, or a choice `neon|papier|nuit`.
- After `=` comes the default, written as any value: `#ffffff`, `neon`, `"Bonjour à tous"`, `3s`.
- A name never read (`let`, `template`, `extern`, `asset`, `data`) gives a warning: often a typo. A name that starts with `_` is not reported.

## Promises of the person

`film.promises.mdsl`, next to `film.mdsl`, holds what the person asked for and must stay true. **It is theirs: never write it.** `project_write` refuses it. When a promise should change, say which and why in your answer; the person writes it.

```mde
promise "Moins d'une minute" { max-duration 60s }
promise "Format vertical" { format 9:16 }
promise "Le logo à la fin" { in-scene last, uses ./logo.tsx }
```

A promise says `format`, `fps`, `captions`, `max-duration`, `min-duration`, `min-scenes`, `max-scenes`, `uses`, `never-uses`, for the whole film or `in-scene <id|first|last>`. Each film compiles against them: a promise not kept is an error (`promesse-non-tenue`). **Change the film, never the promise.**

## Calculations

Between parentheses, done before the render: `($i * 0.5s)`, `("plan-" + $i)`, `(0.93 * sin($angle))`, `min`, `max`, `abs`, `sqrt`, `round`, `floor`, `ceil`, `pow`, `clamp`, `pi`, `== != < >`. Angles are in degrees, as in film.json. A formula the engine computes at each picture, with `t` or `i`, stays a text in quotes, as in film.json: `"sin(t * 3.) * 40."`.

## Errors

Every error comes at once, with its line and what to write instead:

```text
film.mdsl:3:30: erreur [nom-inconnu] $titre n'est pas défini
 aide : vouliez-vous dire « $titres »
```

A key given twice in the same block is an error, not a silent replacement. With `project_write`, each kind of error also comes with its rule and a correct example, under `rules`. From the repository, `mde-lang explain <code>` gives the same: `mde-lang explain type`, `mde-lang explain prop-inconnue`.

## Commands

Through the MCP, `project_write` with `film.mdsl` compiles it and answers with the errors. From the repository: `cargo build --release -p ms-mde-lang`, then `target/release/mde-lang compile film.mdsl -o film.json`, `mde-lang check film.mdsl`, and `mde-lang decompile film.json -o film.mdsl` to turn an existing film into text: it checks that the text gives back exactly the same film.
