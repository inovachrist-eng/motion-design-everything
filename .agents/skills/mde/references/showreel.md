# Showreel, demo reel, film led by the music

Here, no information to get across: we show a hand and an eye. The method stays the same, except for four things.

## What changes

- **The music is the story.** `analyze_rhythm` first. Write one line per group of four or eight beats: what is heard, what is seen.
- **A new idea about every two seconds**, and only one at a time. Fifteen seconds: five to seven ideas, not twelve.
- **A thread all the same**: an object, a colour, that crosses the film and closes the loop. Without it, it is a catalogue.
- "Something useless goes" becomes "what does not surprise goes".

## The construction that works, in 32 beats

| Beats | Role |
| --- | --- |
| 0 to 4 | A simple, perfect gesture. The first picture is never empty |
| 4 to 8 | A burst: one word per beat, each plays its meaning |
| 8 to 16 | A passage from simple to rich, then a suspended moment |
| 16 to 24 | The showpiece, longer than the others: let people look |
| 24 to 27 | The acceleration |
| 27.5 to 28 | **The silence.** Almost nothing on screen |
| 28 to 32 | The name, in one hit, then it stays readable for two seconds |

## What looks professional

1. **A real typeface, huge**, two thirds of the frame. Item `polices` of the atelier. Never letters made of strokes.
2. **The word is the actor**: WEIGHT strikes, SLICE gets cut, STRETCH stretches. Item `mot-qui-agit`.
3. **Real motion blur**, ten to twelve pictures blended on quick gestures. `flou` in `gestes`.
4. **Smooth 3D**: one light, a soft reflection, a shadow at the contact. Swarms of small facets and diamonds everywhere tire people at once. Item `ruban-tisse`.
5. **Each transition comes from an object**: the ball grows and becomes the background, the dots cover the screen, the eye of the tunnel opens. Not the same one twice.
6. **The impact falls on the hit**, the gesture starts before. Check with `project_preview` and `around`, twelve pictures in a row.

## What gives the amateur away

An empty frame between two scenes, counters and codes too small to be read, numbers that measure nothing, decorative lines, the same gesture on every word, music that fades in while the picture strikes.

## Ready items

Canonical English aliases (resolved to their legacy atelier folders): `kinetic-word` (`mot-qui-agit`), `living-grid` (`trame-vivante`, accepts a photo), `word-swarm` (`nuee-en-mot`), `woven-ribbon` (`ruban-tisse`), `shape-tunnel` (`tunnel-de-formes`), `finish` (`finition`), with the tools `gestes`, `polices`, `relief`, `balle`. Common English props (`word`, `words`, `gesture`, `start`, `end`, `background`, `color`, `colors`, `endColor`, `size`, `speed`, `open`, `close`, `shutter`, `ink`, `edge`, `duration`, `font`, `weight`, `width`, `height`, `frame`) and gestures (`slam`, `slice`, `stretch`, `snap`, `spin`, `drop`, `rise`) are mapped automatically. Take two or three, set them for this subject, and draw the opening gesture and the ending yourself: that is where you are recognised.

The soundtrack: `soundtrack ./voix/musique.wav` and `bpm 128`. All the settings: [settings.md](settings.md).
