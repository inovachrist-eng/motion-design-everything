# Sound

A silent film with music laid on top is felt at once. The sound is built with the pictures.

## The order

1. **The voice first**, if it exists: it gives all the durations ([recit.md](recit.md)).
2. Then the **strong moments**: three to six in a short film.
3. Then the **music**, chosen or cut so that its accents fall on them.
4. Then the **places** (wind, street, room), very low: they make a picture true.
5. Last the **sound effects**, one per important event, never one per object.

## Aligning

- `analyze_rhythm` returns the tempo, the second of each beat and the strongest hits. Write `direction.bpm`: each component receives `temps`.
- At `b` beats per minute, a beat lasts `60 / b` s: 100 → 0.6 s. Cut on a first beat, one bar in two or four. Cutting on all of them is tiring.
- The picture arrives 2 to 3 frames **before** the hit, not after: the eye reads more slowly than the ear.
- With a voice, the word commands and the music adapts. A gap of more than 0.2 s is felt.
- A strong moment is announced: rise of 0.5 to 1.5 s, **silence of 0.1 to 0.3 s**, hit, tail.
- Complete silence, once per film, is worth all the effects.

## Levels

| Element | Under the voice |
| --- | --- |
| Music during the voice | 14 to 20 dB less |
| Music without a voice | 6 to 10 dB less |
| Ambience | 22 to 30 dB less |
| Sound effect | 8 to 14 dB less |

The music goes down 0.2 s before the voice and comes back up in 0.6 to 1 s. The whole film: −16 to −14 LUFS, peak under −1 dB. Measure it on the MP4, do not assume it.

## Make or find

`atelier_search` with `kind: "son"` shows what already exists, with its tempo. Where to plug each sound in film.json (`soundtrack`, `audioTrack`, `music`, `soundbeds`): [film-json.md](film-json.md).

A sound found keeps its licence and its address ([medias.md](medias.md)). Without a free source, compute it: wind = filtered noise that breathes, water = higher noise, drum = low note that drops in 35 ms, string = softened noise loop. The same seed always gives the same sound.

## Check

Listen to the beginning, each strong moment and the end. Without an ear, `check_sound`: volume, peak, silences, cut-off end, and the shape of the sound in one line of digits. No script for that. Write "not listened to" if nobody has listened.
