# Sound

A silent film with music laid on top is felt at once. The sound is built with the pictures, and it is half of what people judge: a beautiful film with a poor sound looks cheap.

## The order

1. **The voice first**, if it exists: it gives all the durations ([recit.md](recit.md)).
2. Then the **strong moments**: three to six in a short film.
3. Then the **music**, chosen or cut so that its accents fall on them.
4. Then the **places** (wind, street, room), very low: they make a picture true.
5. Last the **sound effects**, one per important event, never one per object, never one per scene. The full pass is in [son-design.md](son-design.md).

## Where a sound comes from

The atelier is a memory, never a limit: take the best real sound, wherever it is.

1. **`sound_find`** with concrete words ("soft whoosh", "low impact", "wooden door"), never "dramatic sound". It answers with the atelier (what the person already has, measured) **and** the free catalogues, every time: Openverse (most of Freesound) and Wikimedia Commons, CC0, public domain or CC BY only. Of the atelier: `atelier_use`, then `cue <second> <id>`. Of a catalogue: `sound_keep`, which downloads it with its licence read at the source, turns it into WAV, measures it (length, loudness, `hits_at_sec`) and stores it in the atelier and the project. Openverse: about 20 searches a minute, 200 a day.
2. **`sound_make`**, when no catalogue has it: ElevenLabs makes it from a sentence, kept like the others and declared as generated. It needs the key of the person and uses their credits: ask first.
3. **The program**: the names a `cue` accepts (below).
4. **Computed**: wind = filtered noise that breathes, water = higher noise, drum = low note that drops in 35 ms. The same seed always gives the same sound.

A CC BY sound, or one made by an AI, is credited by the render, in the video and in `<video>.credits.txt` ([medias.md](medias.md)).

## Aligning

- `analyze_rhythm` returns the tempo, the second of each beat and the strongest hits. Write `direction.bpm`: each component receives `beat` (legacy alias `temps`).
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

## In film.mdsl (0.7.3)

- `direction { genre tutorial }`: the kind of film sets the loudness, how many strong sounds and how far the music stays under the voice ([son-genres.md](son-genres.md)).
- `direction { … }`: `loudness` (−14 social, −16 default, wins over the genre; mastered whole-film at −1 dBTP without per-scene jumps), `audioTrack`, `soundtrack`, `music`, `soundbeds` (may now coexist cleanly), `bpm`. Details: [settings.md](settings.md).
- `cue 2.4s sub-seismic-impact { volume -6dB, pitch 0.9 }` in a scene: accepts a project file (`./sons/hit.wav`), an atelier sound id, or built-in names (`whoosh-pan`, `pop-card`, `stamp-thud`, `chime-ok`, `type-key`, `tick-packet`, `strike-red`, `impact-sub`, `metal-thud`, `servo-lock`).
- `cue $voice.budget sub-seismic-impact` on a word (`#2` the second time), `cue $beat.9 …` on the 9th beat (needs `bpm`).
- **Place a sound by its hit**, not by its start: `sound_keep` gives `hits_at_sec`, `check_film_sound` gives `hits`. A whoosh that hits 0.13 s after its start, for a cut at 2.8 s: `cue 2.67s`.
- No sound is ever added by itself, at a cut, a layout or a camera move: `sfx false` only silences explicit transition SFX; declared `cue` events always play.
- CC0 atelier sounds have canonical English IDs (with legacy French folder IDs still accepted): `sub-seismic-impact` (`impact-sub-sismique`), `heavy-metal-clang` (`choc-metal-lourd`), `hydraulic-piston` (`verin-hydraulique`), `cinematic-whoosh` (`whoosh-cinematique`), `tension-riser` (`montee-tension`), `urban-wind-ambience` (`ambiance-ville-vent`), `pulse-100` (`pulsation-100`), `impulse-128` (`impulsion-128`).

## Check

Before the render, `check_film_sound` (and `project_preview`) say each sound with the second it hits, a sound a few frames off a cut, too many or none for the genre, a music too close to the voice, the sounds of the atelier left aside. After it, `check_sound` on the MP4. No script for that. Listen to the beginning, each strong moment and the end. Then name **five moments** with their second for the person to listen to, and write "not listened to" if nobody has listened. The checklist: [son-design.md](son-design.md).
