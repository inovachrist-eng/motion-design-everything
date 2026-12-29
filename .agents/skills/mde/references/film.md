# Making a short film: the page that is enough

For a film of less than about a minute, this guide, `VISION.md` and this page are enough. **Open another guide only for a precise need** (the table "Where to find the detail" of the guide). Read neither the code of the engine nor that of the components: `atelier_use` returns the instructions, and the error messages say the rest.

**The person gives a video of themselves?** Start with `project_prepare_video`, then read [video-filmee.md](video-filmee.md).

## 1. Take what exists

`project_create` already shows what the atelier has that is close; `atelier_search` searches with the words of a scene. Then `atelier_use` with all the `ids` wanted, in one call: it returns `scene`, to paste into film.json, and `settings`. Take a component when it shows what is needed; draw yourself the picture people will remember. An object drawn once as paths serves in every scene.

## 2. Write film.json

```json
{ "$schema": "mde/v5", "schemaVersion": "5.0.0", "title": "Sales 2026",
  "direction": { "format": "16:9", "theme": "light-editorial", "fps": 30, "syncMode": "fixed", "voiceSource": "silent", "captions": false, "sfx": false },
  "imports": { "data": { "ventes": "./donnees/ventes.json" }, "assets": { "rue": { "type": "image", "src": "./medias/rue.jpg" } } },
  "scenes": [
    { "id": "rue", "title": "The street", "narrationMode": "silent", "durationSec": 5, "cues": [{ "atSec": 1.2 }, { "atSec": 3 }],
      "transition": { "type": "cut", "duration": 0 },
      "layers": [
        { "use": "image", "props": { "src": "$assets.rue", "zoom": 0.08 } },
        { "use": "grand-chiffre", "place": "bas-gauche", "props": { "valeur": "$data.ventes.total", "unite": "sales" } },
        { "use": "./enseigne.tsx", "de": 1.2, "props": { "couleur": "#e8b04a" } } ] } ] }
```

- `use`: an item of the atelier, a component of yours (`"./enseigne.tsx"`), or `image` (`src`, `centre`, `zoom`), `video` (`src`, `debut`), `fond` (`couleur`, `vers`, `angle`), or `scene-3d`: a place in real 3D (`lieu`, `moment`, `camera`…, see [scene-3d.md](scene-3d.md)), or `scene-hdr`: light, thousands of points, lines that draw themselves, on a dark background ([scene-hdr.md](scene-hdr.md)). The first layer is at the back.
- `place`: `centre`, `haut`, `bas`, `gauche`, `droite`, `haut-gauche`… with `marge`. Without `place`, full frame. `style`: CSS. `de`, `a`: seconds between which it is visible.
- `"$data.ventes.paris.0"`, `"$assets.rue"`, `"$voice.budget"` (second when the voice says this word). Never copy a number by hand.
- With a voice: `"syncMode": "audioTrack", "voiceSource": "audioTrack", "audioTrack": "./voix/voix.wav"`, the transcription in `imports.data`, the duration of the scenes equal to that of the voice. Without a voice, music kept as it is: `"soundtrack": "./voix/musique.wav"`, and `"bpm": 128` so that each component receives `temps`. A sound effect: `"cues": [{ "atSec": 2.4, "sfx": "pop-card" }]` with `"sfx": true` (`whoosh-pan`, `pop-card`, `stamp-thud`, `chime-ok`, `type-key`).
- 20 s per scene at most. Between two scenes: `cut`, `dissolve`, `fadeblack`, `circleopen`, `zoomin`. A text present during the whole film is a layer of each scene.
- All the other settings: [film-json.md](film-json.md). A showreel or a film without a message: [showreel.md](showreel.md).

## 3. Draw to measure

```tsx
import { arrive, voyage } from './atelier/rythme/rythme.ts';
export default function Enseigne({ t, duree, couleur }: { t: number; duree: number; couleur: string }) {
  return <svg viewBox="0 0 1920 1080" style={{ position: 'absolute', inset: 0 }}>…</svg>;
}
```

The whole picture is computed from `t`, the second of the scene: no timer, no randomness, no CSS transition. `arrive(t, start, duration)` for what enters, `voyage` for what moves across. `film` is the second of the whole film, `temps` its beat. Imports: the project, `react`, `lucide-react`. Nothing comes from the Internet.

## 4. Readable and alive

- Main number or word 160 to 320 px and more, text 40 px at least, credit 30 px at least. Margins of 96 px.
- A crowd of objects keeps a few recognisable ones in the foreground: too small, they become a texture.
- Before the code, one line per scene: what is understood, the picture, what changes, what leads to the next. An object from the beginning comes back at the end, changed. The largest movement shows a real fact of the subject.
- Enter in 0.4 to 0.8 s, leave faster, stagger by 0.08 s, stop 0.3 s before the strong moment. An object set down has a shadow that touches it. Further: [animation.md](animation.md).
- A single subject, which takes two thirds of the frame. One bright colour, reserved for what must be looked at. Air between a number and its words.
- Something changes every 3 seconds, for a reason. An object goes from one scene to the next. No rows, no decorative lines.

## 5. Write, look, render

Everything goes through the MCP: the person follows the work in the window.

**Aim for ten turns.** Each turn reads the whole conversation again: that is what costs the most. Put in one send everything that does not depend on the previous answer.

1. `project_write`: film.json, components, data, in a single call; it answers what is wrong. **First a simple version of all the scenes**, to see a picture after a few minutes; the detail comes after having seen it. Then `edits`: only the words that change, all the corrections at once, never a script for that.
2. `project_preview` with `at` (`[0.4, 1.5, 3]`): all the moments in **a single light picture**. Each picture carries its scene and its second. Fix everything at once, look again. To judge a gesture, `around: { scene, sec }`: twelve pictures in a row. `project_read` opens one moment alone, only for a doubt. The music is checked with `check_sound`.
3. `project_render` in `production` when the picture is good, then `project_render_status` with `wait_sec: 50`: it returns the finished film in twelve pictures. `check_sound` on the video for the sound, `audit_mp4_output` with `deep` for frozen pictures. `project_share` makes a 10 MB copy to send; `project_export` makes a GIF, an MP4 under a size or a zip of the project. For a loop, the last picture leads to the first: check both side by side.
4. `atelier_save` for what will serve again, `atelier_feedback` on what you took.

Store: `donnees/`, `medias/` with their cards, `voix/`, and `VISION.md` in ten lines.

Without MCP, from the repository: `node --experimental-strip-types --no-warnings scripts/render-artistique.mjs --spec film.json --preview-only --preview-dir <project>/tmp --preview-at 0.4,1.5,3`, then `--out <project>/sorties/v01.mp4 --cache-dir <ABSOLUTE path>`.
