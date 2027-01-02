# v9 staging

`"$schema": "mde/v9"` keeps the whole v8 format (voice, words, shots, checks) and changes the drawing: each idea has its set in several planes, and there are eight ways of going from one idea to another. An `mde/v8` project is still drawn exactly as before.

## What the author can write

| Field | Where | Effect |
| --- | --- | --- |
| `mood` | scene | `paper`, `night` or `accent`. Without it, the engine alternates |
| `decor` | scene | Tinted photo of the project, behind the content: cut-out silhouette, or whole photo |
| `enter` | scene | `slide`, `rise`, `dive`, `card`, `doors`, `window`, `sheet`, `page`. Without it, the engine chooses |
| `mark` | text | Words of the title underlined with a marker |
| `icon`, `art` | title, number | Large object with volume beside it, on the left or the right |
| `plans` | media | Folder of the cut-out planes: the photo gains depth |

No coordinate, no angle, no colour: all of that stays with the engine.

## Added checks

| Code | Refuses |
| --- | --- |
| `MDE9_STAGING_IN_V8` | A v9 field in a v8 project |
| `MDE9_DECOR_UNKNOWN` | A set without a cut-out silhouette |
| `MDE9_PLANS_OUTDATED` | Planes cut out of another version of the photo |
| `MDE9_LINT_REPEATED_TRANSITION` | The same transition three times in a row, or more than 35% of the film |

## Through the MCP

| Tool | Role |
| --- | --- |
| `film_elements` | Lists what the engine can show |
| `film_check` | Checks the project |
| `film_preview` | Returns one picture per scene, in sheets |
| `film_render` | Starts the render, with all the checks |
| `film_status`, `film_cancel` | Follows or stops the render |

`.mcp.json` declares the server for Claude Code. In a terminal: `node apps/mcp-server/call.mjs film_check '{"project_path":"…"}'`.

## Files

- `packages/mde-core/src/staging.ts`: moods and choice of the transitions.
- `packages/mde-stage/src/depth.ts`: sets, passages, chapter curtain.
- `packages/mde-stage/src/solids.ts`: objects with volume.
- `apps/mcp-server/src/film-tools.ts`: tools of the MCP.

Cutting photos into planes is done by hand today, with an outline for each photo.

## Many real pictures

A title, a number or a caption is placed directly on a full-screen photo or video (`kind: "photo"` or `"clip"`, `place: "full"`). A diagram takes a whole photo as `decor`. The credit of each picture is shown as long as it is on screen.
