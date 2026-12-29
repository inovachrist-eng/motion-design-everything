# Light, matter and characters in volume

Why a 3D picture looks ugly: a single white light, everything of the same matter, an object placed in the void, a camera at the height of nothing. All of it can be fixed without one more shape.

## First, is 3D needed?

A place, an object, a crowd: [scene-3d](scene-3d.md), set in `film.json`, without code and three times faster than `monde-3d` of the atelier. A photo exists: cut it out in layers, it is truer and much faster ([camera.md](camera.md)). The rest of this page serves when you draw yourself.

## Light

| Role | Where | Strength |
| --- | --- | --- |
| Key | from the side, 30 to 60° above | 100 |
| Fill | opposite the key, opposite tint | 15 to 30 |
| Rim | behind the subject | 40 to 80 |

- **A warm light, cold shadows**, or the reverse. Never grey on grey.
- The low sun gives the relief. At noon, everything is flat.
- Haze pushes back and separates the planes; too strong, it erases the subject. The subject stays more contrasted than the background.
- One very bright point per picture: that is where the eye goes.

## Matter

Three things change everything: the **roughness** varies across the surface, the colour is never uniform (5 to 10% of variation), the edges catch the light (small rounding). No pure white and no pure black: 0.03 to 0.85.

Matt plastic: roughness 0.4. Stone 0.9. Polished metal 0.2, and it needs something to reflect. Skin, wax: the light passes through a little, soft red edge.

## Simple character

- Big head (half the height or more): endearing. One head in seven and a half: real adult, hard to get right.
- Eyes low and wide apart, a white dot in each. A blink of 0.12 s every 2 to 5 s.
- It **weighs**: contact shadow, knees that bend, gaze that leaves before the head, head before the body.
- From afar or from behind, a right silhouette beats a failed face. A real person on video beats both.

## Camera

Long focal length (field of 25 to 40°) for an object or a face; wide (55 to 70°) for a place. A foreground, a subject, a background. Place the camera at eye level, or clearly on the ground, or clearly high.

## Fast, even without a graphics card

In order of what it brings:

1. Do not compute what is empty: bound the scene, skip the sky.
2. Compute at 75% then enlarge with a little sharpness and grain.
3. Fewer steps far away and in the shadows.
4. Prepare once what does not change: noise, relief, engraved signs, in an image.
5. An almost still setting: a single picture, then layers.

An optimisation is kept only when measured and looked at: `node scripts/bench-3d.mjs` compares the speed and the likeness.

Randomness comes from a formula on the position or the index, and time from `t` only: two renders give the same picture.
