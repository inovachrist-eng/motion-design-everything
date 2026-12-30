# Sound

A silent film with music laid on top is felt at once. The sound is built with the pictures, and it is half of what people judge: a beautiful film with a poor sound looks cheap.

## The order

1. **The voice first**, if it exists: it gives all the durations ([recit.md](recit.md)).
2. Then the **strong moments**: three to six in a short film.
3. Then the **music**, chosen or cut so that its accents fall on them.
4. Then the **places** (wind, street, room), very low: they make a picture true.
5. Last the **sound effects**, one per important event, never one per object, never one per scene. The full pass is in [son-design.md](son-design.md).

## Where a sound comes from

In this order, and stop at the first that fits:

1. **The atelier**: `atelier_search` with `kind: "son"` and the words of the need ("soft whoosh", "low impact", "calm music 90"). It returns what the person already has, measured, with its tempo and its licence ([atelier.md](atelier.md)).
2. **The sounds of the program**: the names a `cue` accepts (below).
3. **Openverse**, free sounds, most from Freesound: keep only **CC0** and **CC BY**, never NonCommercial, ShareAlike or NoDerivatives. Search with concrete words ("glass shatter", "keyboard typing"), never "dramatic sound". Write each CC BY credit (title, author, licence, address) in the credits of the project. Anonymous use: about 20 searches a minute, 200 a day.
4. **Computed**: wind = filtered noise that breathes, water = higher noise, drum = low note that drops in 35 ms, string = softened noise loop. The same seed always gives the same sound.

A sound found keeps its licence and its address ([medias.md](medias.md)). A sound found or made that could serve again is stored: `atelier_save` with `kind: "son"`.

## Aligning

- `analyze_rhythm` returns the tempo, the second of each beat and the strongest hits. Write `direction.bpm`: each component receives `temps`.
- At `b` beats per minute, a beat lasts `60 / b` s: 100 → 0.6 s. Cut on a first beat, one bar in two or four. Cutting on all of them is tiring.
- The picture arrives 2 to 3 frames **before** the hit, not after: the eye reads more slowly than the ear. A hit late by more than 2 frames is felt.
- With a voice, the word commands and the music adapts: `$voice.word` gives the second of a word. A gap of more than 0.2 s is felt.
- A strong moment is announced: rise of 0.5 to 1.5 s, **silence of 0.1 to 0.3 s**, hit, tail.
- The music follows the story: it can drop its bass or step back for a section, then come back full for the end or the call to action.
- Complete silence, once per film, is worth all the effects.

## Levels

| Element | Under the voice |
| --- | --- |
| Music during the voice | 14 to 20 dB less |
| Music without a voice | 6 to 10 dB less |
| Ambience | 22 to 30 dB less |
| Sound effect | 8 to 14 dB less |

The music goes down 0.2 s before the voice and comes back up in 0.6 to 1 s.

| The film goes to | Whole film | Peak |
| --- | --- | --- |
| TikTok, Reels, Shorts, YouTube | −14 LUFS | under −1 dB |
| A presentation, a website | −16 LUFS | under −1 dB |

Measure it on the MP4, do not assume it. Louder than −13 is turned down by the platform and often crackles; quieter than −18 is turned up with its noise.

**Vertical clips:** the sound starts on the first picture, without a silent lead-in. TikTok adds its own ending with its own hit after the film: end your sound cleanly (a tail or a 0.3 s fade), do not add a last boom.

## In film.mdsl (0.7.1)

- `direction { … }`: `loudness` (−14 social, −16 default, mastered whole-film at −1 dBTP without per-scene jumps), `audioTrack`, `soundtrack`, `music`, `soundbeds` (may now coexist cleanly), `bpm`. Details: [film-json.md](film-json.md).
- `cue 2.4s impact-sub-sismique { volume -6dB, pitch 0.9 }` in a scene: accepts a project file (`./sons/hit.wav`), an atelier sound id, or built-in names (`whoosh-pan`, `pop-card`, `stamp-thud`, `chime-ok`, `type-key`, `tick-packet`, `strike-red`, `impact-sub`, `metal-thud`, `servo-lock`).
- Automatic whooshes at every scene change are gone: `sfx false` only silences explicit transition SFX; declared `cue` events always play.
- Seven new CC0 sounds ship in the atelier (`impact-sub-sismique`, `choc-metal-lourd`, `verin-hydraulique`, `whoosh-cinematique`, `montee-tension`, `ambiance-ville-vent`, `pulsation-100`).

## Check

Listen to the beginning, each strong moment and the end. Without an ear, `check_sound`: volume, peak, silences, cut-off end, and the shape of the sound in one line of digits. No script for that. Then name **five moments** with their second for the person to listen to, and write "not listened to" if nobody has listened. The checklist: [son-design.md](son-design.md).
