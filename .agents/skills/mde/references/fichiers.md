# Storing a film

```text
films/<short-name>/
  VISION.md           intention, audience, mood, wanted, refused, assumptions; sources of the facts
  film.mdsl           the film: its only source
  film.json           made by the program from film.mdsl: never written, never read
  scene.html          the custom pages, if there are any
  donnees/            the numbers provided, as they are
  voix/               voix.wav, voix.txt, transcription.json
  medias/             images kept, each with its .media.json card
  REPRISE.md          if the work stops before the end (see below)
  sorties/            v01.mp4, v02.mp4… and the .srt files
  tmp/                previews, tests, cache
```

If the user gives another output folder, follow it and keep these names.

- **Names**: lowercase, digits and hyphens. No `final`, `final2`, `-avant-photos`.
- **Versions**: `v01`, `v02`… for the MP4 files only. The history of the project belongs to Git, not to copies of files.
- **Never a script** in a film. A need that comes back becomes an option of a tool of `scripts/`, with a test.
- **Paths** relative to the project, except `--cache-dir`, which must be absolute.
- **Temporary files**: everything goes in `tmp/`, emptied after delivery. The pieces of a render remake themselves.
- **Cleaning**: keep the last version and the one the user approved. To delete anything else, show the list, check that a copy exists, wait for the agreement.
- **Git**: texts and data only, without `film.json`. No video, no voice, no heavy image, no key.

## Resuming interrupted work

As soon as a film goes beyond one session, keep `REPRISE.md`, **rewritten** at each finished step, twenty lines at most: what is done and checked · the next action, precise · what is still open · the decisions made and their reason. Whoever resumes reads this file and `VISION.md`, nothing else. Finished work no longer needs it.

## Deliver

Say in a few lines: where the film is, its duration, what was checked, what remains imperfect, the credits due.

## When Motion Studio is open

A project is a folder, and the window shows it at once. Create it with the MCP tool `project_create`: it gives the path, with `medias/`, `voix/` and `sorties/` already made. `workspace` reads or changes the folder where projects are born, only if the person asks.

Start the render with `project_render`, then follow it with `project_render_status`: it is the queue the person sees. A film led by the voice needs `voix/voix.wav`. Drafts and caches go in the data folder of the program, not in the project.
