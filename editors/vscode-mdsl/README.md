# film.mdsl in VS Code

Colours, brackets, folding and snippets for `film.mdsl`, the language of Motion Design Everything. The language itself is described in [film-mdsl.md](../../.agents/skills/mde/references/film-mdsl.md).

## What you get

- **Colours**: the words of the language (`scene`, `layer`, `object`, `let`, `for`, `if`, `match`, `extern`, `promise`…), the types (`text`, `number`…), `..$base`, the settings, `$names`, numbers and their units (`600ms`, `20cm`), colours (`#ff4d12`), paths (`./title.tsx`), comments, and code between backquotes kept as one block.
- **Snippets**: type `film`, `scene`, `layer`, `scene-3d`, `object`, `keyframe`, `light`, `cue`, `let`, `template`, `template-typed`, `extern`, `include`, `for`, `if`, `match`, `code`, `asset`, `default` or `promise`, then Tab.
- **Markdown**: a ` ```mdsl ` block in a `.md` file gets the same colours.
- `//` and `/* */` with the usual comment shortcut, brackets that close by themselves, blocks that fold.

It does not check the film: `mde-lang check film.mdsl` and Motion Studio do.

## Install

From this folder:

```powershell
npx @vscode/vsce package
code --install-extension mdsl-0.1.0.vsix
```

Or copy this folder into `%USERPROFILE%\.vscode\extensions\` (Windows) or `~/.vscode/extensions/` (Linux), then restart VS Code. Cursor and Windsurf read the same `.vsix`.
