# Animating: the numbers of movement

For a scene drawn by hand. A component of the atelier already has its good settings. These are starting points: look, then adjust.

## The sentence of the movement

Before the first scene, one line in `VISION.md`: how things arrive, travel and leave in **this** film. Example: "everything has weight: slow start, cushioned arrival, 0.9 s, nothing bounces". A luxury film, a game and an archive do not move alike. One family of curves, one direction of travel per sequence.

## Curves

`rhythm` (atelier) gives them all: `arrive`, `voyage`, `ressort`, `souffle`.

| What happens | Curve | Duration |
| --- | --- | --- |
| Enter | `arrive`: fast then gentle | 0.4 to 0.8 s |
| Leave | the reverse: gentle then fast | three quarters of the entrance |
| Go from one point to another in the frame | `voyage` | 0.6 to 1.2 s |
| Camera | `voyage`, or a curve through points | 2 to 6 s |
| Object with weight | `ressort`, an overshoot of 3 to 8% | 0.6 to 1 s |
| Rotation or continuous scrolling | constant speed | the whole scene |

- The duration follows the **square root** of the distance: four times further, twice as long.
- A constant speed on an arrival looks like a robot. Bounce everywhere looks like a toy.

## Giving weight

1. **Anticipate**: 0.1 to 0.2 s in the opposite direction, 5 to 10% of the gesture.
2. **Go**: the shortest part. Squash and stretch at equal volume: if the height is `s`, the width is `1/s` (`s` between 0.85 and 1.15; beyond that, cartoon). Squash from the point of contact, not from the centre.
3. **Overshoot, then settle** in 0.2 to 0.4 s. What is attached (hair, rope, shadow, label) arrives 2 to 4 frames later.
4. **A contact shadow** that tightens and darkens when the object comes down. Without it, it floats.

A living gesture follows an arc, not a straight line.

## Several things at once

- Stagger by 0.06 to 0.12 s, in reading order or from what causes them. 0.8 s at most in all: beyond that, tighten.
- Never two elements exactly together with the same curve: shift one of them by 2 to 4 frames.
- A cause before each effect: the hand touches, then the door opens. The line arrives, then the box lights up.
- **A stop of 0.3 to 0.7 s before the strong moment.** It is what makes it strong.
- The key word holds at least 0.5 s + 0.3 s per word once settled.

## Depth

Three layers slide at different speeds: background 0.2, subject 1, foreground 1.3 to 1.6. The foreground is blurred, dark, and cut by the edge. A single photo: [camera.md](camera.md).

## Going from one scene to the next

In order of strength: the same shape at the same place in both pictures · an object that carries the frame away · entering a detail · the clean cut on a word or a hit · the fade, for passing time only. Keep the direction and the speed through the cut: if the picture leaves to the left, the next one arrives moving left. The eye must already be in the right place.

## Opening the film

A single movement on the subject itself, in the first seconds:

- **Enter**: the camera moves towards an opening of the subject (door, window, screen), and the next scene is inside.
- **Shrink**: the full-frame picture becomes a detail of a larger one.
- **Spread**: the picture is born between two words and pushes them out of the frame.
- **Assemble**: the pieces of the real object join, one per word.
- **Hold**: a strong, still picture, a voice. Often the best choice.

## Motion blur

Only when an object covers more than 3% of the frame per picture. The simplest: a stretch in the direction of the gesture, plus a light blur. Averaging several pictures per final picture is more beautiful and multiplies the render time by as much.

## Check

Three pictures: one at a quarter of the gesture, one in the middle, one settled. If the quarter and the middle are ugly, the gesture is ugly. Then the scene with the sound off: is it still understood?
