# film.mdsl: say what is accepted, and keep the promises

The second page of the language, after [film-mdsl.md](film-mdsl.md). Read it when the film uses component files (`./x.tsx`) or templates, or when `project_write` speaks of `type`, `prop-inconnue`, `prop-manquante` or `promesse-non-tenue`.

## Say what is accepted

Write these first: then a mistake stops at the line that makes it, before the render.

```mdsl
extern ./titre.tsx { texte: text, couleur: color = #ffffff, taille: number 40..200 = 120 }

template carte(titre: text, duree: time 1s..8s = 3s, ton: neon|papier = neon) {
  layer ./titre.tsx { texte $titre, couleur match $ton { neon #19c8ee, papier #333333 } }
}
```

- **`extern`** describes a component file: every `layer ./titre.tsx` of the film then gets only these props, of these types, each prop without `=` is required, and one left out receives the value after `=`. A new prop is added to the `extern` first. Only props are checked: `place`, `marge`, `style`, `de`, `a` belong to the layer.
- **Types**: `text`, `number`, `time`, `length`, `angle` (each can take a range, `number 40..200`, `time 0.5s..8s`), `color`, `bool`, `list`, `block`, `path`, `any`, or a choice `neon|papier|nuit`.
- After `=` comes the default, written as any value: `#ffffff`, `neon`, `"Bonjour à tous"`, `3s`.
- A name never read (`let`, `template`, `extern`, `asset`, `data`) gives a warning: often a typo. A name that starts with `_` is not reported.

## Promises of the person

`film.promises.mdsl`, next to `film.mdsl`, holds what the person asked for and must stay true. **It is theirs: never write it.** `project_write` refuses it. When a promise should change, say which and why in your answer; the person writes it.

```mdsl
promise "Moins d'une minute" { max-duration 60s }
promise "Format vertical" { format 9:16 }
promise "Le logo à la fin" { in-scene last, uses ./logo.tsx }
```

A promise says `format`, `fps`, `captions`, `max-duration`, `min-duration`, `min-scenes`, `max-scenes`, `uses`, `never-uses`, for the whole film or `in-scene <id|first|last>`. Each film compiles against them: a promise not kept is an error (`promesse-non-tenue`). **Change the film, never the promise.**
