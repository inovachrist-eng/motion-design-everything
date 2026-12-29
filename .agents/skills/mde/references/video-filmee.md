# Filmed video: the person speaks, you draw around them

The person gives a video of themselves. They expect an edit they could not have made: their real voice, their real face, no dead time, and pictures that show what they say at the moment they say it.

They are the subject. The drawing serves their sentence; it does not cover it.

## 1. Prepare

`project_prepare_video` with the path of their video. It removes the silences, keeps their voice, cuts into passages of one scene each, writes a film.json that already plays, and returns a ruled contact sheet.

- **Read the sheet:** each square is a tenth. The middle of the face gives `visage: { "x": 0.5, "y": 0.4 }`, to put in each `presentateur`.
- **Read again what is said** (`passages[].dit`). A sentence that failed or is repeated: run again with `remove`. A useful breath cut off: `keep`. The original video is never touched.
- **The words.** `mots.par` says where they come from. `entendus` (heard) or `donnes` (given): `$voice.mot` is exact. `repartis` (spread): within a tenth of a second, sometimes half a second; look before aligning a hit. `aucun` (none): ask the person for their text, or whether the listening program may be installed (`install_hearing`, 199 MB, once, the voice stays on the computer). Never without their yes.
- `pause: 0.45` gives a lively rhythm. For a calm story, 0.8.

## 2. Write the score

One line per sentence, before touching film.json:

`what they say · what we show · where they stand · the word that triggers`

| They say | Show | They stand |
| --- | --- | --- |
| something to someone, an emotion, a confession | nothing: them, and their words | `plein`, or `serre` for the sentence that counts |
| a number | `grand-chiffre`, or `courbe` if it evolves | `gauche` |
| a screen, a gesture in a program | `ecran-montre`, their real capture | `bulle` |
| code, a command | `code-qui-s-ecrit`, three to six real lines | `gauche` |
| a before and an after | `avant-apres` | `parti` |
| a sound, their voice, music | `onde-sonore` | `bulle` |
| the sentence to remember | `carton`, one to five words | underneath, still speaking |
| a place, a period, a crowd | `scene-3d`, a real photo | `parti`, then they come back |
| an object, an idea of their own | draw it, custom | `gauche` or `droite` |

**Most sentences need nothing.** A drawing every 4 to 8 seconds is enough; in between, their face carries the film.

## 3. Edit

```json
"layers": [
  { "use": "fond", "props": { "couleur": "$data.style.couleurs.plan", "vers": "$data.style.couleurs.fond" } },
  { "use": "presentateur", "props": { "video": "$assets.moi-2", "visage": { "x": 0.5, "y": 0.42 }, "coupes": [3.23, 5.57],
      "cadres": [{ "a": 0, "cadre": "plein" }, { "a": 3.1, "cadre": "gauche" }, { "a": 7.9, "cadre": "serre" }] } },
  { "use": "code-qui-s-ecrit", "de": 3.3, "a": 7.8, "props": { "code": "…", "x": 0.45, "largeur": 0.52, "regards": [{ "a": "$voice.blancs", "lignes": [2] }] } },
  { "use": "sous-titres", "props": { "forts": ["blancs"], "x": 0.5 } }
]
```

- **Keep `coupes`.** At each silence removed, the frame tightens or widens a little: the jump becomes a choice.
- **The drawing arrives 0.1 to 0.2 s before the word**, never after. The person moves aside first, the drawing enters next, it leaves before they come back.
- One drawing at a time. During a `carton`, or when the screen already writes the sentence, `sous-titres` keeps quiet (`cacher`).
- A `fond` under the person: it appears as soon as they make room.
- The first shot is the person, saying the strongest sentence. No animated title before.
- Vertical (9:16): `haut` and `bas` in place of `gauche` and `droite`. Keep the bottom fifth and the right edge free: the phone puts its buttons there.
- **Their voice comes first.** Music stays 18 to 20 dB below; a sound effect only when something large lands.

## 4. A style that changes in one file

Colours, sizes and place of the words live in `donnees/style.json`, read with `$data.style.…`. "Make it darker" becomes one line, and only the scenes that read this file are drawn again.

The person likes someone's editing: `study_video` on the file they have. It returns the pace of the shots, the colours, the movement and a contact sheet. **Take the look, not the content:** not their images, nor their sentences, nor their music, nor their signature. Tell the person what you took and what you changed.

## 5. Look

`project_preview` in the middle of each drawing, and just before and after each move. Then five questions:

1. Is the face whole and well placed in each frame? Does nothing pass in front of it?
2. Without the sound, do we understand what they are talking about?
3. Is there a passage of more than 8 seconds where nothing changes? One of less than 2 seconds where everything changes?
4. Are the words on screen exactly theirs?
5. Do we recognise this person, or is it everyone's editing?

## What is not done

- Changing their face, their body or their voice, or making them say what they did not say. A cut that turns the meaning of a sentence around is part of this.
- Inventing a number to fill a drawing.
- Showing another filmed person without knowing whether they agree: ask.
- The drawing **behind** the person does not exist yet: they would have to be cut out picture by picture. Say so if asked.
