# Sound by kind of film

Write the kind in `direction { genre tutorial }`. The render then aims at its loudness, and `check_film_sound` counts the sounds and the music under the voice against it. `loudness` written in the film wins.

| genre | Whole film | Strong sounds in 30 s | Music under the voice |
| --- | --- | --- | --- |
| `tutorial` | −16 LUFS | 4 | 20 dB |
| `product` | −14 | 6 | 14 dB |
| `ad` | −14 | 8 | 12 dB |
| `social` | −14 | 6 | 14 dB |
| `documentary` | −16 | 3 | 18 dB |
| `story` | −16 | 4 | 16 dB |
| `music-video` | −14 | 3 | 10 dB |
| `data` | −16 | 5 | 18 dB |
| `lesson` | −16 | 2 | 22 dB |
| `trailer` | −14 | 8 | 10 dB |
| `event` | −16 | 3 | 16 dB |
| `ambient` | −18 | 1 | 20 dB |

Clicks, keys and ticks shown on screen are not counted as strong sounds.

## What each one needs

- **tutorial**, a software or a gesture shown step by step: the voice first. A click or a key on the frame of each action seen, a soft chime when a step is done. Music very low, or none while explaining.
- **product**, a launch: the music rises to the reveal; silence of 0.2 s, then a low hit on the name. Light interface sounds on what moves.
- **ad**, 15 to 30 s: dense. A sound on each cut that carries meaning, a riser before the offer, silence before the brand, the logo on a clean hit.
- **social**, a vertical clip or a face to camera: sound from the first picture, the stressed words carried by a pop or a whoosh, a clean end. The platform adds its own ending.
- **documentary**: the places are heard (street, wind, room, crowd), very low. Effects only for real events. The music waits for the voice, comes up between ideas.
- **story**, a narrative: the music follows the emotion and changes at the turn. One complete silence at the strongest moment. A sound for each event of the plot, none for decoration.
- **music-video**, a music film or a showreel: the music leads (`soundtrack`, `bpm`). Cuts on its first beats, `cue $beat.n` for the few added sounds.
- **data**, figures explained: a soft tick when a figure lands, never on each digit that counts. Calm music that steps back when a figure is said.
- **lesson**, a long lesson: the voice alone or nearly. Music only between parts, a short sound to open a new chapter.
- **trailer**, a film or a game: rises, silences, low hits on the titles. The loudest moment is kept for the end, the title after it.
- **event**, an invitation, a ceremony, a church event: warm music, a chime on the date and on the place, nothing that rushes.
- **ambient**, a loop, a meditation, a waiting screen: one ambience that breathes, made to loop (`sound_make` with `loop`), no hit, a long fade.

A film between two kinds takes the calmer one for the levels, and borrows the moments of the other. A kind not in this list: write none, the defaults (−16 LUFS, 6 strong sounds, 14 dB) hold, and say in one line which kind it is closest to.
