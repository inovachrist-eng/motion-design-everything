# Story and rhythm

## Finding the story

A subject is not a story. "Coffee" is a subject; "a cherry everyone throws away becomes what everyone waits for in the morning" is a story. It takes someone or something, who wants or endures, an obstacle, and a change.

1. **Look for the truth.** Read the primary source: the creator's account, the manual, the archive. The surprising detail is almost always there, and it is better than what we would invent.
2. **Write the story in one sentence**, with a "but" or a "yet". Without that word, there is no tension.
3. **Open on a question or a contradiction**, not on a definition. The answer comes late.
4. **Give each scene a reason:** it answers the previous one and calls for another ("so", "but"). If the link is "and then", cut or move.
5. **End on a reversal or an echo of the beginning**, not on a summary.

**Something travels.** An object, a person, an hour or a place from the beginning comes back at least twice, the same but **changed**: full then empty, new then worn, here then there. The last picture answers the first with what we have learnt.

A film without a voice tells a story too: through the order of the pictures, an object that changes, three or four words on screen.

## The strong moment comes from a fact

Look in the source for the fact that can **be seen changing**, and give it the largest movement of the film. An effect that shows no fact is not a strong moment.

| The subject gives | Show it with |
| --- | --- |
| an hour, a night, a season | the light turning over the same place |
| a quantity hard to imagine | the same thing in familiar objects, then pulling back |
| a before and an after | the same frame, one inside the other |
| a making, a procedure | an object being built before our eyes |
| a journey | a crossing without a cut, from place to place |
| a detail and the whole | pulling back from very close to very far |
| a hidden cause | we follow the trail, from the sign to the origin |

## Writing without tics

A voice written by an AI is recognised, and people drop out. Read aloud and remove:

- in French, « plongez », « au cœur de », « véritable », « bien plus que », « à l'ère de », « révolutionnaire », « incontournable », « voyage » when nobody is travelling; in another language, their equivalents ("dive in", "at the heart of", "much more than", "in the age of", "revolutionary", "must-have", "journey");
- "it's not X, it's Y", the question followed by its answer, the pairs "One place. One story.", the lists of three in every sentence;
- the precise detail invented to sound true: an hour, a first name, a percentage. It is false, so it is forbidden;
- the sentence that would work for any subject. Replace it with the fact.

## The voice

1. The written text, if it exists, is the reference for the spelling; the audio is the reference for the time.
2. Run `align-narration.py` with `--text`. It lists in `differsFromScript` what does not match: listen to these passages again, then correct with `--corrections`. Guess nothing.
3. Synthetic voice: `node scripts/tts-local.mjs --text … --out …`. Write as people speak, 4.5 words per second at most, without stage directions. Convert to WAV 48 kHz before the alignment.
4. In a voiced film, `say` copies the voice word for word, in order, without a gap.

## Breaking down

- **Read everything** before writing a scene. Find the reversals: they are the acts.
- A sequence = a question. A scene = an idea, written in `idea`. A beat (`beat`) = 1.5 to 8 s.
- A long documentary fits in 5 or 6 acts; a film of less than 30 s has only one.
- **First picture:** the subject is understood in 2 s. The title, if there is one, arrives large and early.
- **Last picture:** it concludes and stays at least 2 s. Closing credits only if someone must be credited.

## The card of a scene

One line per scene, before making it. If a box stays empty, the scene is not ready:

`what is understood (one thing only) · the picture · what changes · what leads to the next · duration`

The duration leaves time to read **and** to look. Read the column "what is understood" again from top to bottom: that is the film. Mark a single strong moment, and the calm that precedes it.

## From meaning to picture

| `function` | The viewer must… | First choice |
| --- | --- | --- |
| `figure` | remember a number | The number alone, very large, with its unit readable |
| `comparison` | see a gap | Bars at the same scale |
| `trend` | follow an evolution | Curve, with the important point annotated |
| `context` | know where they are | Real photo or video |
| `testimony` | hear someone | Quote and source |
| `mechanism` | understand a chain of events | Diagram built step by step |
| `question` | wonder | Short text, calm picture |
| `statement` | remember an idea | A sentence, a held picture |
| `rupture` | be surprised | Clear change of scale or light |

## Rhythm

- The object appears **when its word is spoken**, never more than 0.2 s after.
- Alternate dense and calm: no more than three dense scenes in a row, one calm beat per minute.
- Not three times in a row the same composition or the same transition.
- Reading time without a voice: 0.5 s + 0.3 s per word.
- Do not fill a silence: let the picture live.
- Do not write on screen the sentence being heard: write the word, the number or the name to remember. Subtitles only if they are asked for, in a `.srt` beside.
