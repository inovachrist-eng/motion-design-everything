**English** · [Français](README.fr.md)

# Caret, written twice

The video at the top of the [main README](../../README.md), one minute long. The same film is here in both formats, to show why MDE left JSON for its own language.

- [`mdsl/`](mdsl/film.mdsl): the film as it is written, with its components, its painting and its music. The video was rendered from it.
- [`json/`](json/film.json): the same film as JSON. **It is only there to be compared**: MDE no longer accepts a film written this way, and nothing in the project reads this file.

| | `film.json` | `film.mdsl` |
| --- | --- | --- |
| Lines | 2,989 | 161 |
| Characters | 100,435 | 7,137 |
| Characters without the indentation of the JSON | 45,526 | 7,137 |
| Lines for the eighty dominoes | 2,162 | 16 |
| Places where the blue of the cursor is written | 16 | 2 |

Measured on these two files.

## Why we changed

**1. One idea was written eighty times.** In JSON, each domino is a block of 27 lines, with its position already computed:

```text
"position": [1.8967823333377463, 0.03, 0.30721170214986065],
"tourne": [0, -9.2, 0]
```

In `film.mdsl`, a domino is described once, with the formula of the spiral, and a loop does the rest:

```mdsl
for i in 0..80 {
  include domino { i $i }
}
```

A hundred dominoes? Change `80`. In JSON, you write twenty more blocks, or a program that writes them.

**2. A value had no name.** Here, `let accent = #1f3dff` gives its colour to the cursor, the 3D object and the titles. In JSON the code is copied everywhere, and a forgotten copy goes unnoticed.

**3. A mistake was hard to find.** The language knows the names and the settings of the film. One missing letter gives the line and the correction, before any render:

```text
film.mdsl:48:36: error [nom-inconnu] $acent is not defined
 48 |       matiere { nom laque, couleur $acent }
    |                                    ^
 help: did you mean "$accent"
```

**4. An AI pays for each character.** It reads and writes the film again at each correction. Less text leaves it more room for the pictures.

**5. No notes were possible.** JSON has no comments. `film.mdsl` says why a camera moves, beside the line that moves it.

## What did not change

The engine still receives JSON: MDE compiles `film.mdsl` into an internal `film.json` before drawing. Both files here therefore give the same pictures. You never open that file, and you never write it.

## Render it

Copy the `mdsl/` folder into your Motion Studio folder and open it in the window, or from the repository:

```powershell
cargo build --release -p ms-mde-lang -p ms-scene
node --experimental-strip-types scripts/render-artistique.mjs --spec examples/caret/mdsl/film.mdsl --out caret.mp4
```

The painting is *The Fifer* by Édouard Manet (1866), in the public domain. The music was computed for this film. The fonts are under the OFL licence, in `mdsl/atelier/polices/`.
