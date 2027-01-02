<h1 align="center">How Motion Design Everything works</h1>

<p align="center">
  You describe a video to your AI. Your computer draws it, frame by frame, and gives you an MP4.<br>
  This guide shows how, without any knowledge of code.
</p>

<p align="center">
  <img src="../assets/visual-guide/film-eau.webp" width="100%" alt="A short film: mountains under snow, a sailing boat in the evening, a jar in front of a house, a palm grove, a city at night, then the mountains again">
</p>

<p align="center"><sub>"Le chemin de l'eau" (The path of water), a real MDE film. Nothing was filmed: every frame is computed. Its files are in <a href="../examples/le-chemin-de-l-eau/film.mdsl">examples/le-chemin-de-l-eau</a>.</sub></p>

| You want to | Go to |
| --- | --- |
| Understand in one minute | [The essentials](#the-essentials) |
| Use it | [1. Getting started](#1-getting-started) |
| Know who does what | [2. The studio](#2-the-studio-who-does-what) · [3. The skills](#3-the-skills-the-ais-trade) |
| See how a picture is born | [4. Movement](#4-how-a-picture-starts-to-move) · [5. The effects](#5-the-visual-effects) · [6. 3D](#6-3d-and-the-camera) · [7. The journey of a number](#7-the-journey-of-a-number-to-the-film) |
| Look under the hood | [8. Rust, Node.js and the SDK](#8-under-the-hood-rust-nodejs-and-the-sdk) |
| Get a quick answer | [9. Common questions](#9-common-questions) · [The small dictionary](#the-small-dictionary) |

## The essentials

**1. You say what you want to see.** For example: "a village at the edge of the desert, in the evening, and the camera moves closer".

**2. The AI writes it in a few lines**, in a file you can read:

```json
{ "use": "scene-3d", "props": { "lieu": "village", "moment": "soir", "camera": "avance" } }
```

**3. MDE draws.** Change a single word, `moment`, and the light changes by itself: `aube` (dawn), `jour` (day), `soir` (evening), `nuit` (night).

<p align="center"><img src="../assets/visual-guide/heures-3d.webp" width="100%" alt="The same village at dawn, by day, in the evening and at night: the light, the shadows and the sky change"></p>

**4. The AI looks at the result, criticises it and corrects it.** Then MDE assembles the pictures and the sound.

**5. You watch your film** and ask for a change in your own words. Only the part concerned is redone.

## 1. Getting started

| Step | What you do |
| --- | --- |
| **1. Download** | Take the zip for your system from the [latest release](https://github.com/inovachrist-eng/motion-design-everything/releases/latest): about 170 MB for Windows, 210 MB for Linux. Unzip it |
| **2. Install and open** | Windows: launch `MotionStudio-Installer.exe`, keep the suggested folder or choose your own, then "Ouvrir Motion Studio" (Open Motion Studio). Linux: `./MotionStudio`. The window opens. When you close it on Windows, the program waits near the clock; click its icon to come back |
| **3. Connect your AI** | On the **Modèles** (Models) page: with your account, with a key, or with a model of your PC. An AI you already use elsewhere, such as Claude Code or Cursor, is connected from the **Réglages** (Settings) |
| **4. Ask** | Write your idea in the bar at the bottom, as you would to a person. Or press **Monter une vidéo de moi** (Edit a video of me) and choose a video where you speak |

> [!NOTE]
> Windows may show "Windows protected your PC": the program is not signed yet. At the first launch, it also downloads the browser that draws the films (130 MB, only once).

**Updating**: when a new version is out, a band on the first page offers it. "Mettre à jour" downloads only the files that changed, then "Redémarrer maintenant" puts it in place. Réglages > Mises à jour turns this off or looks now. The new installer still works too: it recognises the version in place and keeps your films, your memory and your settings. **Uninstalling**: Windows Settings, Apps. Your films stay.

A request that works well gives **the subject, the length and the facts**:

> Make me a 20-second film about my bakery: 1,240 loaves a day, 7 shops, 92% of customers satisfied.

You can also be very short: "a video about my bread". The AI chooses the rest and tells you its choices. Then correct it in your own words: "slower at the beginning", "at night rather than by day".

## 2. The studio: who does what

<p align="center"><img src="../assets/visual-guide/vue-ensemble.svg" width="100%" alt="You, the AI and the window talk to the program, which uses the atelier and the engines to make the MP4"></p>

Imagine a film studio:

| In a studio | In MDE | What it gives you |
| --- | --- | --- |
| The client, who has the idea | **You** | You ask in your own words |
| The director, who writes the scenes | **The AI**, for example Claude Code | You write no code |
| The school where they learned | **The skills** | A few words are enough |
| Their phone to the studio | **The MCP**, the list of the AI's tools | The AI creates, watches and renders the film itself |
| The floor manager | **The program**, `MotionStudio.exe` | It puts the requests in a queue, so as not to choke your computer |
| The sets already built | **The atelier** | The next film starts from what already worked |
| The cameras and the editing | **The engines** | They draw every frame, flat or in 3D, and add the sound |
| The screening and editing room | **The window** of Motion Studio | You follow the work live, play the video, point at what is wrong, move the scenes |

### The film: a stack of layers

A film is a file, `film.mdsl`, that lists **scenes**. A scene stacks **layers**, like transparent sheets.

<p align="center"><img src="../assets/visual-guide/calques.svg" width="100%" alt="A background, an object and a text are stacked to give the final picture"></p>

So one layer can be changed without touching the others. And when a scene changes, it alone is redrawn:

<p align="center"><img src="../assets/visual-guide/cache.svg" width="100%" alt="When scene 3 changes, it alone is redrawn"></p>

### The queue: one film after another

<p align="center"><img src="../assets/visual-guide/file-des-rendus.svg" width="100%" alt="A requested film waits, is drawn, then it is finished or failed with the reason"></p>

You can ask for several films at once. On a small PC, they go through one by one.

### The atelier: the memory

It is empty when you install the software, and it fills up by itself. With each creation, it remembers what the AI made, what was used together and what it looked for without finding. The more two things are used together, the stronger their link: finding one leads to the other.

Beside it, the software lends its library of ready-to-use effects. It does not clutter your memory: an effect appears there only once one of your films has used it.

<p align="center"><img src="../assets/visual-guide/atelier.svg" width="100%" alt="Network of linked effects; Rythme and Dessin are used by many others"></p>

What is used often stays at the top. What is no longer used fades little by little from the searches, without being deleted. An entry is only called "proven" if something shows it.

<details>
<summary><b>The tools the AI calls, in order</b></summary>

<br>

| The AI calls | What happens |
| --- | --- |
| `project_create` | The film's folder is created; the AI receives the essentials of the method, your tastes and the effects close to the subject |
| `atelier_use` | The chosen effects are copied into the film |
| `project_write` | The scenes are written, then checked |
| `project_preview` | The AI **sees** its film at several moments, and corrects it |
| `project_render` | The film goes into the queue |
| `atelier_save` | What worked is kept for the next film |

</details>

## 3. The skills: the AI's trade

The MCP gives the AI **hands**. A **skill** gives it the **trade**: a written guide, which it reads before working. The one for films is called `mde`. It has twenty pages, and the AI opens only those that are useful.

<p align="center"><img src="../assets/visual-guide/skills.svg" width="100%" alt="A short request goes through the mde guide, which opens only the useful page out of twenty"></p>

| What it learns there | A few pages | What you see on screen |
| --- | --- | --- |
| **Telling a story** | story, direction | An opening that catches you, a strong moment, an ending |
| **Making things move** | animation, camera, staging | Gestures that have weight, a camera that has a reason to move forward |
| **Drawing** | drawing, volume, 3D scene | Recognisable objects, a chosen light |
| **Making it heard** | sound | A clear voice and music that leaves it room |
| **Correcting itself** | critique, defects | The AI looks at its real frames and corrects the weak point before showing you |

It receives the right advice **at the right time**, even without access to the code:

| When | What MDE gives it |
| --- | --- |
| **The project is created** | The method, your tastes and the list of useful pages |
| **It watches its film** | The questions of a demanding art director |
| **The film is finished** | How to present it to you |

Three rules never move: no invented figure, every photo keeps its licence and its author, and your tastes, noted in `VISION.md`, come before its own.

> [!TIP]
> A skill is text. A lesson added to it serves every film that follows, without touching the code.

## 4. How a picture starts to move

<p align="center"><img src="../assets/visual-guide/image-par-image.svg" width="100%" alt="A loaf arriving from above, at five moments"></p>

This is the principle of the cartoon. At 30 frames per second, the eye sees a continuous movement.

MDE does not record the screen: it **computes** the picture of each moment. A slow computer takes more time, but it produces the same smoothness.

After that, everything is in the way of moving:

<p align="center"><img src="../assets/visual-guide/mouvements.svg" width="100%" alt="Four curves: arrive, voyage, ressort, souffle, each followed by a ball"></p>

| Movement | The effect on the viewer | What for |
| --- | --- | --- |
| `arrive` (arrives) | Crisp, decided | A title, a number coming in |
| `voyage` (travels) | Calm, natural | The camera, an object that moves |
| `ressort` (spring) | Lively, joyful | An object that lands |
| `souffle` (breath) | Present, never frozen | A set, a light |

## 5. The visual effects

Here are eight effects from the atelier, drawn by MDE for an imaginary bakery.

<table>
  <tr>
    <td width="50%"><img src="../assets/visual-guide/effet-foule.webp" width="100%" alt="The camera pulls back over 1,240 loaves"><br><b>Counted crowd</b><br>One object, then hundreds, in the exact number.<br><i>Makes a large quantity felt.</i></td>
    <td width="50%"><img src="../assets/visual-guide/effet-part.webp" width="100%" alt="92 loaves out of 100 light up"><br><b>Lit share</b><br>A wave lights up 92 out of 100.<br><i>Replaces a pie chart, and is easier to remember.</i></td>
  </tr>
  <tr>
    <td><img src="../assets/visual-guide/effet-rue.webp" width="100%" alt="The shutters of seven shops go up"><br><b>Street that opens</b><br>The shutters go up one by one.<br><i>Counts places and gives an atmosphere.</i></td>
    <td><img src="../assets/visual-guide/effet-jours.webp" width="100%" alt="The sun rises three times"><br><b>Days going by</b><br>The sun rises and sets.<br><i>Makes the wait felt.</i></td>
  </tr>
  <tr>
    <td><img src="../assets/visual-guide/effet-points.webp" width="100%" alt="Points separate into two groups"><br><b>Matter made of points</b><br>Grains separate into groups.<br><i>Compares two masses at a glance.</i></td>
    <td><img src="../assets/visual-guide/effet-mots.webp" width="100%" alt="The sentence Le pain respire (The bread breathes) is born word by word"><br><b>Words carried by the voice</b><br>Each word is born when the voice says it.<br><i>Directs attention to a single word.</i></td>
  </tr>
  <tr>
    <td><img src="../assets/visual-guide/effet-profondeur.webp" width="100%" alt="The camera moves towards the street, the text grows faster"><br><b>Planes in depth</b><br>What is near moves faster than what is far.<br><i>Gives relief to a flat picture.</i></td>
    <td><img src="../assets/visual-guide/effet-orbite.webp" width="100%" alt="Three cards turn around a centre"><br><b>Cards in orbit</b><br>The one being talked about comes to the front.<br><i>Presents several things without lining them up.</i></td>
  </tr>
</table>

The **large number** in the first four is a ninth effect, placed on top. The effects combine.

### Going from one scene to the next

<table>
  <tr>
    <td width="20%"><img src="../assets/visual-guide/passage-cut.webp" width="100%" alt="Clean cut"><br><b>cut</b><br><i>Clean, fast</i></td>
    <td width="20%"><img src="../assets/visual-guide/passage-dissolve.webp" width="100%" alt="Dissolve"><br><b>dissolve</b><br><i>Gentle, time passes</i></td>
    <td width="20%"><img src="../assets/visual-guide/passage-fadeblack.webp" width="100%" alt="Passage through black"><br><b>fadeblack</b><br><i>A page is turned</i></td>
    <td width="20%"><img src="../assets/visual-guide/passage-circleopen.webp" width="100%" alt="Opening in a circle"><br><b>circleopen</b><br><i>A reveal</i></td>
    <td width="20%"><img src="../assets/visual-guide/passage-zoomin.webp" width="100%" alt="Zoom in"><br><b>zoomin</b><br><i>We enter the subject</i></td>
  </tr>
</table>

### Sound

| Element | Its effect |
| --- | --- |
| The voice | It is in command: the words and the objects arrive when it says them |
| The music | It gives the mood, and goes down when the voice speaks |
| The small sounds | They give weight to a gesture: a knock, a breath, a note |

## 6. 3D and the camera

MDE has its own 3D engine. The AI chooses a place, a time of day and a camera movement, then sets down objects. No need for Blender or any other software.

<p align="center"><img src="../assets/visual-guide/lieux-3d.webp" width="100%" alt="Ten places: desert, temple, pyramids, statue, city, mountains, sea, studio, village and forest"></p>

<p align="center"><sub>The ten starting places, as they are: desert, temple, pyramids, statue, city, mountains, sea, studio, village, forest.</sub></p>

| You can change | For example |
| --- | --- |
| **The time of day** | dawn, day, evening, night |
| **The weather** | snow, rain, dust, embers, mist |
| **What is placed in it** | 32 shapes, from a jar to a house, or a `.glb` model found elsewhere |
| **The material** | gold, wood, marble, water, a photo of your own |
| **The camera** | it moves forward, pulls back, rises, runs alongside, turns around |

### Why it is fast

<p align="center"><img src="../assets/visual-guide/triangles.svg" width="100%" alt="Before, each point of the picture was searched for one by one; now the shape is made of triangles prepared once"></p>

This is the method of video games. Measured on a laptop with an integrated graphics chip, in 1920×1080, not counting the titles or the encoding:

| Scene | Before | Now |
| --- | --- | --- |
| Desert | 387 ms per frame | **40 ms** |
| Pyramids | 140 ms | **36 ms** |
| Temple | 109 ms | **35 ms** |
| City | 110 ms | **42 ms** |

In a real film, the titles and the encoding come on top: "Le chemin de l'eau" lasts 24 seconds and took about two minutes on this same PC.

**What it cannot do:** faces up close, text with volume, smoke or fabric in the wind. For that, a real photo or a real video looks better.

### How depth fits on a flat screen

<p align="center"><img src="../assets/visual-guide/perspective.svg" width="100%" alt="Two loaves of the same size: the nearer one takes up more room on the screen than the farther one"></p>

This is **perspective**. MDE redoes this calculation for every shape, at every frame. It then adds the light and the fog, which gently fades what is far away.

### Which depth to choose?

| Level | What it is | Its name in MDE | When to use it |
| --- | --- | --- | --- |
| **1. Planes** | Flat pictures, more or less far away | `plans-en-profondeur` | Giving life to a photo |
| **2. Cards** | Flat cards that turn in space | `cartes-en-orbite` | Presenting several things |
| **3. 3D scenes** | A place with volume, with shadows and reflections | `scene-3d` | Showing what cannot be filmed |

> [!TIP]
> More 3D does not mean more beautiful. MDE's guide first recommends a real photo cut into planes. 3D is useful when the **volume** or the **journey** brings something.

<details>
<summary><b>Two other, older ways</b></summary>

<br>

**The small objects** of the engine for long documentaries, built piece by piece. There are 16, here are six of them:

<p align="center"><img src="../assets/visual-guide/objets-3d.webp" width="80%" alt="A house, a factory, coins, people, a pair of scales and steps are built in volume"></p>

**The stylised world** `spatial-world`, made of simple shapes that the camera crosses without a cut:

<p align="center"><img src="../assets/visual-guide/monde-3d.webp" width="80%" alt="The camera moves towards an arch, turns, passes near a tower, then arrives in front of a large ring"></p>

</details>

### The camera

There is no real camera: it is a computed point of view. So it can go anywhere.

<p align="center"><img src="../assets/visual-guide/gestes-camera.svg" width="100%" alt="Six gestures: move forward, zoom, slide, turn around, tilt, focus"></p>

**Moving forward** and **zooming** look alike, but watch the loaf. When the camera moves forward, it grows faster than the mountain: we are moving. When it zooms, everything grows the same: we stay where we are.

For a `scene-3d`, one word is enough: `avance` (forward), `monte` (up), `longe` (alongside), `orbite` (around). For a precise path, you set down waypoints and MDE draws the curve.

<details>
<summary><b>Directing the camera point by point</b></summary>

<br>

The example comes from the stylised world `spatial-world`. A `scene-3d` follows the same idea with `trajet`.

You do not drive it frame by frame. You set down a few **waypoints**, and MDE draws a smooth curve between them.

<p align="center"><img src="../assets/visual-guide/vol-camera.svg" width="100%" alt="The 3D world seen from the sky: the camera follows a curve through four points, with the picture seen at each one"></p>

A waypoint is written in one line:

```json
{ "atSec": 2.6, "eye": [-520, 340, 560], "target": [0, 230, -300], "fovDeg": 48, "rollDeg": -2 }
```

| Setting | In plain words | Its effect |
| --- | --- | --- |
| `atSec` | At which second | The rhythm of the journey |
| `eye` | Where the camera is | Up close: intimate. From above: you understand the whole |
| `target` | What it looks at | The subject of the picture |
| `fovDeg` | The width of the view | Wide: vertigo and space. Narrow: everything tightens |
| `rollDeg` | The tilt | A little speed or tension |
| `focusDist` | The sharp distance | Photos placed elsewhere become blurred |

</details>

## 7. The journey of a number to the film

Let us follow a single number, **1,240 loaves a day**. The orange ball follows its path.

<p align="center"><img src="../assets/visual-guide/chemin-de-la-donnee.svg" width="100%" alt="The number 1240 is written in a file, pointed to by the scene, checked, given to the effect, drawn frame by frame, assembled with the sound, then put away in the film"></p>

| Step | What goes in | What comes out | Why |
| --- | --- | --- | --- |
| **1. Write** | Your number | A data file | It exists in only one place |
| **2. Point to it** | The name of the number | A scene | Nobody copies it out, so no typing mistake |
| **3. Check** | The scene | An approval, or a clear error | An error shows before you have waited for the render |
| **4. Compute** | 1240 | The place of 1,240 loaves | The drawing says exactly the number |
| **5. Draw** | The moment `t` | A still picture | The same request always gives the same picture |
| **6. Assemble** | The pictures and the sound | One video per scene, then the film | Unchanged scenes are reused |
| **7. Put away** | The finished film | `sorties/v01.mp4` | A failed or interrupted film never gets here |

<details>
<summary><b>And if something goes wrong?</b></summary>

<br>

| Problem | What MDE does |
| --- | --- |
| The name of the number is misspelled | It stops at step 3 and says which one |
| A scene does not draw | It stops the render and gives the scene and the second |
| The program is closed in the middle of a render | The film takes back its place in the queue at the next launch |
| You render again | The old film stays, the new one is called `v02` |

</details>

<details>
<summary><b>Where are the files of a film kept?</b></summary>

<br>

```text
mon-film/
├── VISION.md      the idea, in a few lines
├── film.mdsl      the scenes
├── donnees/       the figures
├── medias/        the photos and the videos
├── voix/          the recorded voice
└── sorties/       the finished films
```

</details>

## 8. Under the hood: Rust, Node.js and the SDK

This part is for the curious. MDE is made of two worlds, each for what it does best: **Rust** organises and draws the 3D, **Node.js** draws the rest.

<p align="center"><img src="../assets/visual-guide/rust-et-node.svg" width="100%" alt="Rust asks Node.js for a render, which answers with the progress and calls the 3D engine for scenes with volume"></p>

### Rust: the floor manager and the 3D

Rust is a language that gives fast and light programs. MDE has two: `MotionStudio.exe`, which organises everything, and `moteur-3d.exe`, which draws the scenes with volume.

| The advantage | What it changes for you |
| --- | --- |
| **Light** | `MotionStudio.exe` takes about 23 MB of memory at rest: it can stay open all day |
| **Its own window** | Drawn by the graphics card, without a browser |
| **Solid** | Rust spots many errors before the program even starts |
| **It does several things at once** | The window answers while a film is being drawn |
| **It keeps hold of its teams** | You stop a render: it also closes the browser and FFmpeg, nothing is left running |
| **It remembers** | The queue is saved: it survives a restart |

<details>
<summary><b>The Rust libraries, one by one</b></summary>

<br>

| Library | Its role in MDE |
| --- | --- |
| `eframe` (egui) | Draws the window and its pages |
| `axum` | Answers the AI's tools, on your computer only |
| `tokio` | Carries out several tasks at the same time |
| `sqlx` and SQLite | Keep the queue, the renders and the settings |
| `sysinfo` | Measures the processor and the memory |
| `tray-icon` | Shows the icon near the clock |
| `sha2` | Gives a file a fingerprint, to know whether it has changed |
| `wgpu` | In the 3D engine: puts the graphics card to work, on Windows as on Linux |

</details>

### Node.js: the film crew

Node.js runs JavaScript outside the browser. MDE chose it for a simple reason: **the web already has excellent tools for text and animation**.

Rust starts it for a render and stops it at the end. So between two films, the engine takes no memory.

<table>
  <tr><th>Step</th><th>Library</th><th>What it does</th></tr>
  <tr><td rowspan="2"><b>Check</b></td><td><code>zod</code></td><td>Refuses a request that is badly filled in, and says why</td></tr>
  <tr><td><code>esbuild</code></td><td>Prepares in an instant the effects written in React</td></tr>
  <tr><td rowspan="4"><b>Draw</b></td><td><code>react</code></td><td>Builds each effect as a part with settings</td></tr>
  <tr><td><code>tailwindcss</code></td><td>Gives the colours, the sizes and the spacing</td></tr>
  <tr><td><code>lucide</code>, <code>simple-icons</code></td><td>Provide the icons and the logos</td></tr>
  <tr><td><code>shiki</code></td><td>Colours the computer code shown on screen</td></tr>
  <tr><td><b>Animate</b></td><td><code>gsap</code></td><td>Sets the entrances and exits in the ready-made layouts</td></tr>
  <tr><td><b>Speak</b></td><td><code>msedge-tts</code></td><td>Reads the text aloud and gives the second of each word</td></tr>
  <tr><td><b>Film</b></td><td><code>playwright-core</code></td><td>Drives an invisible browser, in the engine for long documentaries</td></tr>
  <tr><td><b>Listen to the AI</b></td><td><code>@modelcontextprotocol/sdk</code></td><td>Presents the MCP tools to the AI</td></tr>
</table>

FFmpeg is not a library: it is a separate program, which Node.js calls to edit the video.

### The Artistique SDK: the translator

An **SDK** is a toolbox for making something. MDE's is called **Artistique**. It turns a few lines into an animated picture.

<p align="center"><img src="../assets/visual-guide/sdk.svg" width="100%" alt="The SDK receives a short description, checks it, turns it into a web page, and this page gives the picture of any moment"></p>

The AI says **what** to show. The SDK takes care of the **how**. It accepts two ways of working:

| Way | What it is | What for |
| --- | --- | --- |
| **The ready-made layouts** | 29 templates in 6 families: editorial, cinema, data, code, 3D, site capture | Going fast |
| **The atelier's effects** | Parts with settings, to combine, with your own drawings | A film that looks like no other |

**Its strength: saving memory.** It never keeps the whole film open.

<p align="center"><img src="../assets/visual-guide/memoire.svg" width="100%" alt="MDE keeps a single scene in memory and stores the finished scenes on disk"></p>

A scene is drawn, stored on disk, then forgotten. On four test films, without 3D, a full render took between 600 and 735 MB at its peak, browser included, on a PC with 8 GB. The 3D engine adds some when a film uses it: up to 724 MB in our measurements. A more powerful computer draws several scenes at a time, to go faster.

**Its effect:** the AI writes less, makes fewer mistakes, and a small computer is enough.

## 9. Common questions

| Question | Answer |
| --- | --- |
| **How long does a film take?** | It depends on the computer and the film. Example measured on an 8 GB laptop without a dedicated graphics card: a 24-second 3D film, in 1920×1080, in about two minutes |
| **Does everything stay with me?** | The film is drawn and stored on your computer. What goes through the Internet: the AI, if it answers online, the photo search, and the Edge voice if you choose it (its text is sent to Microsoft) |
| **Do I have to pay?** | MDE is free of charge and open source. The AI you connect has its own price |
| **What computer do I need?** | Windows or Linux. An 8 GB laptop is enough, a graphics card goes faster. On Linux, 3D needs a Vulkan driver. Mac has never been tried |
| **And if I do not like the result?** | Say so in your own words. The old film stays, the new one is called `v02` |
| **Where are my films?** | In `Vidéos/Motion Studio` (your Videos folder), one folder per film. You can change the place in the Settings |

To launch MDE from its code, instead of the zip: `.\scripts\start-dev.ps1`, explained in the [README](../README.md#working-on-mde).

Three films to open and copy: [the path of water](../examples/le-chemin-de-l-eau/film.mdsl) (3D), [the tour of the effects](../examples/visite-des-effets/film.mdsl) (the bakery of this guide), [the stylised world](../examples/visite-3d/film.mdsl).

## The small dictionary

| Word | In plain words |
| --- | --- |
| **Render** | The moment when the computer makes the video |
| **Scene** | A moment of the film, with its set |
| **Layer** | One sheet of the picture, placed on the others |
| **Component** | A ready-made effect, with settings |
| **Skill** | A guide the AI reads before working |
| **MCP** | The list of tools an AI can use |
| **`.mdsl`** | The text of a film, readable by the computer and by you |
| **3D engine** | The program that draws a place with volume, with its light |
| **ms** | A millisecond: there are 1,000 in a second |
| **Perspective** | What is far away looks smaller |
| **SDK** | A toolbox for making something |
| **Rust** | The language of the program and of the 3D engine |
| **Node.js** | What runs the drawing engine |
| **Library** | Code already written by others, which we reuse |
| **FFmpeg** | The tool that turns pictures into video |
| **MP4** | The final video file, readable everywhere |

Going further: [the architecture](ARCHITECTURE.md), [the 3D engine](architecture/moteur-3d.md), [the skills](architecture/skills.md), [the AI's tools](MCP_SPECIFICATION.md), [the software plan](PLAN_LOGICIEL.md).
