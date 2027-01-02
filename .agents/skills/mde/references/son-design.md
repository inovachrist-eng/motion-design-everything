# The sound design pass

What a sound designer does after the edit, done by you before the person listens. The rules and levels are in [son.md](son.md); this page is the gesture, in order.

## 1. List the moments

Read the film, not the sound. A moment deserves a sound when something **happens** that the viewer must feel:

- a hard cut or a change of place;
- a word the film stresses (`$voice.word`), a number that lands, a title that appears;
- an object that hits, opens, breaks, clicks, a key pressed on screen;
- the reveal, the turn of the story, the end.

Write them as a list: second, what happens, why it matters. Keep **three to six strong moments** in a short film, plus a few small accents (clicks, keys) if the picture shows them. A moment that only decorates is struck off: a sound on everything is a sound on nothing.

## 2. One sound per moment, from the right place

For each moment, `sound_find` with concrete words: the atelier answers first, then Openverse (CC0 or CC BY), kept with `sound_keep`. Then the names of the program, then computed ([son.md](son.md)).

| What happens | Sound | Placement |
| --- | --- | --- |
| Hard cut, change of place | short whoosh | its middle on the cut |
| Something arrives fast | whoosh, then pop | pop on the frame it stops |
| A number, a title lands | low impact or soft thud | on the first frame where it is readable |
| A click, a key, a toggle on screen | click, key press | on the frame of the action, never before |
| Success, done | soft chime | on the moment, short |
| Error, wrong answer | error tone, glitch | on the hit; let the tail run into the next shot |
| Reveal, climax | rise, 0.1 to 0.3 s of silence, impact | rise ends where the silence starts |

The same sound used three times reads as a pattern: vary it, or keep it for one meaning (one sound = one kind of event).

A sound is placed by its hit, not its start: `sound_keep` gives `hits_at_sec`, `check_film_sound` gives `hits` for each sound. For a rise that hits 2.4 s in, on the hit at 8 s: `cue 5.6s`. Each cue takes `{ volume -6dB }` to sit lower.

## 3. Keep the voice and the music

The effects go **under** the voice and the music (8 to 14 dB under the voice). Never move or cut a word for an effect. If an effect falls on a word, move the effect, not the word, or drop it.

## 4. Score before anyone listens

Before the render, `check_film_sound`: fix what it says. After the render, `check_sound` on the MP4, then write this table in your report:

| Check | Aim | Seen |
| --- | --- | --- |
| Whole film | −14 LUFS (`social`, `product`, `ad`, `music-video`, `trailer`) or −16 (`tutorial`, default), set by `direction { genre … }` ([son-genres.md](son-genres.md)) or `loudness` | … |
| Peak | under −1 dB | … |
| Sync | each strong moment within 2 frames of its picture | … |
| Balance | music 14 to 20 dB under the voice, measured in the pauses | … |
| Silences | only the ones wanted | … |
| End | not cut, a tail or a fade | … |

What cannot be measured is written as "not measured", not as passed.

## 5. Five moments to listen to

End with five moments for a human ear, each with its second and what to listen for:

1. the first second (does the sound start with the picture?);
2. the strongest moment (is the hit on the picture?);
3. the moment with the most layers (voice, music, effect: is the voice still clear?);
4. one quiet moment (is there noise, a hiss?);
5. the last two seconds (does it end cleanly?).

## 6. Leave the atelier richer

`atelier_feedback` on each sound used: did it fit, at what level. A sound from Openverse is already in the atelier (`sound_keep`). One made for this film that could serve again: `atelier_save`, `kind: "son"`, with its licence, its length, the second it hits and when to use it. Next time, `sound_find` finds it first.
