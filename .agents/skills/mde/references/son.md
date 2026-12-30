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

## In film.mdsl, today

- `direction { … }`: `audioTrack` (the voice), `soundtrack` (a music kept as it is, no voice), `music` (background, looped, goes down under the voice), `soundbeds` (an ambience from one scene to another), `bpm`. Each one and its limits: [film-json.md](film-json.md). `music` and `soundbeds` do not go with `audioTrack`: with a voice and a music, mix them beforehand and give the result as `audioTrack`.
- `cue 2.4s pop-card` in a scene: a sound on a moment. Names: `whoosh-pan`, `pop-card`, `stamp-thud`, `chime-ok`, `type-key`, `tick-packet`, `strike-red`. They need `sfx true`.
- `sfx true` also adds a sound at **each change of scene** (an impact on the first, a whoosh on the others), and `sfx false` removes the `cue` sounds too. With many short scenes, that is one whoosh per cut: prefer fewer, longer scenes, or a film where each cut deserves its sound.
- The voice is levelled scene by scene; the whole film is not. Always measure the final MP4.

## Check

Listen to the beginning, each strong moment and the end. Without an ear, `check_sound`: volume, peak, silences, cut-off end, and the shape of the sound in one line of digits. No script for that. Then name **five moments** with their second for the person to listen to, and write "not listened to" if nobody has listened. The checklist: [son-design.md](son-design.md).
