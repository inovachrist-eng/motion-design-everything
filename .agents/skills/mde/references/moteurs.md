# Making a film here

## Choosing the engine

| Situation | Engine | Commands |
| --- | --- | --- |
| Filmed story, brand film, silent film, custom visual, anything that needs its own staging | **Custom page**: components set in film.mdsl ([atelier.md](atelier.md)) and drawings made for this film ([page.md](page.md)) | `render-artistique.mjs` |
| Pure declarative 2D scenes (`text`, `shape`, `mask`, `image`, `group`) | **`ms-2d` fast-path**: renders directly in Rust with zero Chromium (disabled when captions are on) | `render-artistique.mjs` |
| Long documentary, many numbers and scenes | **Voiced film** `mde/v9` ([format.md](format.md)): places the objects and follows the words by itself | `mde8.mjs` |

Limits of the voiced film: it needs a real narration (no fake silent track), its timeline spaces dates evenly, its charts have no tick marks, its diagrams stay small and its image credit is fixed at 22 px.

Examples to read, not to copy: [exemples/voix](../exemples/voix/film.mdsl), [exemples/page](../exemples/page/film.mdsl).

## Commands

Everything needed is here: **do not read the code of the engine or of the scripts**, it is long and teaches nothing more. An error says what to fix.

From the root of the repository. `mde8` = `node --experimental-strip-types --no-warnings scripts/mde8.mjs`, `page` = `node --experimental-strip-types --no-warnings scripts/render-artistique.mjs`.

```text
# Voice (python and model: see the header of the script). The spelling comes from the written text, the times come from the voice
<python> scripts/align-narration.py voix.wav --model <model> --text voix.txt --srt film.srt --out transcription.json

# Voiced film
mde8 check film.mdsl
mde8 preview film.mdsl --out tmp/apercu [--scenes a,b]
mde8 render film.mdsl --audio voix.wav --out sorties/v01.mp4

# Custom page
page --spec film.mdsl --preview-only --preview-dir tmp/apercu --preview-at 1.5,4,8 [--only-scenes a,b]
page --spec film.mdsl --out sorties/v01.mp4 --cache-dir <ABSOLUTE path> [--profile draft]

# Always, on the finished film
node scripts/audit-mp4.mjs --mp4 sorties/v01.mp4 --deep
```

The preview of the page returns `planche.jpg`, a single light picture with all the moments asked for, three per row: **look at it first**. Open a whole picture only to check a detail. `--preview-at` counts in seconds of each scene.

The preview is fast, the render is long: fix on the preview, render when it is good, one render at a time. Unchanged scenes are kept in the cache.

## Sounds of the page

- A sound plays only where the film names it: `cue 2.4s <sound>` in a scene, or `transition { sfx <sound> }` at its start. A sound is an id of the atelier, a file (`./sons/porte.wav`), or a name of the program. Nothing is added to each scene. How to choose them: [son.md](son.md).
- The whole film is brought to `direction.loudness`, or to the one of its `genre` (−16 LUFS by default).
- Between two scenes: `transition { type cut, duration 0 }`, or `dissolve`, `fadeblack`, `smoothleft`, `circleopen`, `zoomin`.

## MCP tools

- Voiced film: `film_elements`, `film_check`, `film_preview`, `film_render`, `film_status`
- Page: `validate_mde_strict`, `preview_mde_scenes`, `render_mde_project`, `audit_mp4_output`
- Material: `web_search`, `read_webpage`, `search_stock_media`, `download_media`, `capture_webpage`, `search_icons`
- Fast audio QA/iteration (no frame re-render): `preview_audio` (LUFS, peak, silences, hits), `remux_audio` (`-c:v copy` audio swap in ~1 s)

On the command line, a job started by `film_render` does not survive the call: add `--follow`, or use `mde8 render`.

## Staying clean

- One film = one film.mdsl, if needed an HTML page and its data. No throwaway script that makes the film: the page itself reads the data and the words with `window.MDE`. A missing capability is added to the tool, or mentioned at delivery.
- The MP4 is not retouched afterwards: fix the source and run again. Otherwise the source lies.
- No working text on screen: "scene 3", name of the engine, instruction.
