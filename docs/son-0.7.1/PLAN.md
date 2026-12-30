# MDE 0.7.1 — Le son

Plan écrit le 30 décembre 2026 sur la branche `feat/son-0.7.1`, à partir de main en 0.7.0.

But : qu'un film MDE sonne comme un montage fait par un monteur son, sans que la personne ait à toucher au mixage, et que l'atelier fournisse vraiment les sons au lieu d'être ignoré.

## 1. Ce que montrent les deux vidéos de référence

Les deux vidéos sont des TikTok verticaux (576 × 1024, 30 images/s, AAC stéréo 44,1 kHz à 128 kb/s). Le son a été **mesuré** avec ffmpeg (loudness EBU R128 par bande de fréquence, silences, largeur stéréo, attaques aiguës et graves, régularité du battement) et le contenu **lu** sur des images clés et sur les sous-titres incrustés. Personne ne les a écoutées : ce qui suit ne dit rien du timbre de la voix ni du style de la musique.

Les 3 à 4 dernières secondes de chaque vidéo sont la fin ajoutée par TikTok (logo, choc grave, puis 2,8 s de silence). Elles ne viennent pas des créateurs et sont exclues des conclusions.

### Vidéo 1 — « Claude n'entend pas ce qu'il monte » (52 s, face caméra)

**Ce qu'elle dit :** les vidéos montées par Claude sont bonnes, mais leurs effets sonores sont mauvais, parce que Claude n'entend pas. Trois remèdes :

1. **Une bibliothèque de sons libres** tenue par l'équipe de WordPress, plus de 5 millions de sons (whoosh, clics, impacts), utilisable en collant le lien dans Claude Code. Le nom est flouté ; la description (« moteur de recherche de médias sous licence libre », WordPress, Creative Commons) correspond à Openverse.
2. **Un skill « sound designer »** : Claude trouve les moments de la vidéo qui ont besoin d'un son et pose un vrai enregistrement de ta bibliothèque sur l'image exacte. La musique et la voix restent. Avant que tu écoutes, le skill note la synchronisation, l'équilibre et le volume, puis nomme cinq moments à vérifier à l'oreille.
3. **Un dépôt « des oreilles »** : il décrit seconde par seconde ce qu'on entend (événements étiquetés sur un spectrogramme : « clavier mécanique », « whoosh rapide », « bloc de bois ») pour que l'agent corrige ce qui tombe mal. Le dépôt montré est **earshot** (Leonxlnx, licence MIT, calcul sur processeur).

**Ce qu'on mesure :**

| Mesure | Valeur | Lecture |
| --- | --- | --- |
| Volume intégré | −12,1 LUFS | Très fort, au-dessus des −14 LUFS où les plateformes ramènent le son |
| Écart de volume (LRA) | 2,3 LU | Très compressé : la voix reste toujours au même niveau |
| Crête | 0,0 dBFS | Touche le maximum : risque de saturation |
| Voix | au centre | Les côtés sont 18 dB plus bas que le centre |
| Fond | grave constant vers −20 LUFS | Un lit musical ou une pièce, toujours présent |
| Effets | attaques aiguës sur les coupes | Exemple : coupe à 6,47 s, attaque à 6,50 s |
| Début | son dès la première image | Pas d'entrée silencieuse |

### Vidéo 2 — « Cinq dépôts qui font de Claude un motion designer » (45 s, voix off)

**Ce qu'elle dit :** 1 Cinetic (une vidéo de lancement dans ton style), 2 Reanimate (refait une animation image par image), 3 motionmaxxing (règle le timing de chaque mouvement), 4 **Librosa** (trouve les battements de ta musique et pose les animations dessus), 5 **WhisperX** (place les mots à la milliseconde). Son écran final montre une timeline à cinq pistes : film, référence, courbes, battements, mots.

**Ce qu'on mesure :**

| Mesure | Valeur | Lecture |
| --- | --- | --- |
| Volume intégré | −18,2 LUFS | Trop bas pour un réseau social : la plateforme le remonte, avec ses propres réglages |
| Écart de volume | 6,5 LU | Plus vivant que la vidéo 1 |
| Voix / musique | 8 à 14 dB d'écart | Mesuré dans les pauses de la voix (9,5 s, 11 s, 18 s, 22,5 s) |
| Sections | le grave de la musique baisse d'environ 8 dB de 15 à 27 s, puis revient à 28 s | La musique marque le passage à « Numéro cinq » |
| Effets | attaques sur les mots mis en avant et les changements de plan | |

### Ce qu'on retient pour MDE

1. **Un volume final constant et visé** : −14 LUFS pour les réseaux, crête sous −1 dB. Les deux vidéos montrent les deux erreurs : trop fort et saturé, ou trop bas.
2. **Un son par moment important, posé sur l'image**, jamais un son par objet ni un son par scène.
3. **La musique sous la voix, avec un écart mesuré**, et une musique qui suit la structure : elle se retire pour une section, revient pour la fin.
4. **Le son commence à la première image**, et le film finit son propre son proprement : sur TikTok, la plateforme ajoute sa fin.
5. **Vérifier sans oreille** : des mesures, une liste d'événements datés, la synchronisation avec les coupes, et cinq moments nommés pour une écoute humaine.
6. **Des sons libres, avec licence**, cherchés avant d'être calculés.

## 2. Ce que MDE sait faire aujourd'hui (main, 0.7.0)

| Sujet | Aujourd'hui | Où |
| --- | --- | --- |
| Voix | normalisée à −16 LUFS **scène par scène**, LRA 11 | `scripts/render-artistique.mjs`, lignes 231 à 253 |
| Volume final | **aucune passe sur le film entier** ; `check_sound` dit seulement « trop fort / trop bas » | `apps/mcp-server/src/sound.ts` |
| Effets automatiques | `sfx true` : un impact sur la 1re scène puis **un whoosh à chaque changement de scène**, volume fixe 0,20 | `render-artistique.mjs`, lignes 203 et 1207 |
| Effet sur un moment | `cue 1.2s pop-card` : **seulement 7 sons calculés** (whoosh-pan, pop-card, tick-packet, strike-red, stamp-thud, chime-ok, type-key) | `packages/artistique/src/sfx.ts` |
| Sons enregistrés | 19 fichiers dans `packages/mde-render/sfx`, **pas livrés** avec le programme (licence), remplacés par des sons calculés | `sfx.ts`, `soundFile` |
| Musique | `music` (volume 0,11, baisse sous la voix par compresseur, seuil fixe), `soundtrack`, `soundbeds` ; `music` et `soundbeds` **ne vont pas avec `audioTrack`** | `references/film-json.md` |
| Rythme | `analyze_rhythm` donne le tempo et les battements ; `bpm` donne `temps` aux composants | déjà l'équivalent de Librosa |
| Mots | `$voice.mot` donne la seconde d'un mot (transcription whisper.cpp locale) | déjà l'équivalent de WhisperX |
| Atelier | `atelier_search` accepte `kind: "son"`, mais l'atelier de départ n'a **qu'un son** (Impulsion 128), et un son d'atelier ne peut servir que de bande-son entière | `packages/atelier-depart/sons` |
| Skill | `references/son.md` : un bon ordre et une table de niveaux, mais rien sur la passe de sound design ni sur l'atelier sonore | `.agents/skills/mde` |

**Le cœur du problème :** le skill dit « un son par événement important », mais le rendu pose un whoosh à chaque scène et ne sait placer sur un moment que 7 sons calculés. L'IA ne peut donc pas suivre son propre guide, et l'atelier ne lui sert à rien pour les effets.

## 3. Le plan, par ordre de priorité

Coût : **petit** = moins d'une journée, **moyen** = un à trois jours, **grand** = plus. Suivant ta règle, chaque nouveauté **remplace** l'ancienne façon : pas d'ancien chemin gardé en secours par défaut.

### P1 — Un mastering final du film entier (petit)

**Quoi :** une seule passe sur le son complet du film, en deux temps (mesure puis correction) : volume visé, crête limitée, fondu de fin. La normalisation scène par scène de la voix est **retirée** : elle fait sauter le niveau d'une scène à l'autre et écrase les silences voulus.

**Réglage :** `direction { loudness -14 }` (−14 pour les réseaux, −16 par défaut pour le reste, crête −1 dB). Peut aussi être une promesse dans `film.promises.mdsl`.

**Gain :** un niveau égal du début à la fin, aucune saturation, et la plateforme ne retouche plus le son. C'est le défaut le plus visible des deux vidéos de référence.

**Coût :** une fonction dans le rendu, un champ dans le langage (`ms-mde-lang`), un test qui rend un film et mesure −14 ± 1 LUFS.

### P2 — Les sons de l'atelier posables sur un moment (moyen)

**Quoi :** `cue` accepte un son de l'atelier ou un fichier du projet, avec son volume :

```mdsl
cue 2.4s whoosh-doux                 // un son de l'atelier, par son id
cue $voice.budget ./sons/caisse.wav  // un fichier du projet, sur un mot
cue 6s impact-grave { volume -10dB }
```

`atelier_use` d'un son renvoie la ligne `cue` (ou `music`, `soundtrack`) prête à coller, comme il renvoie déjà une scène. Les 7 sons calculés deviennent des éléments de l'atelier de départ, au même rang que les autres.

**Gain :** l'atelier sert enfin pour les effets ; l'IA cherche, trouve, colle une ligne. Chaque son garde sa licence et sa mesure.

**Coût :** le compilateur `.mdsl`, `collectSceneSfxEvents`, `atelier_use`, la vérification du film (un son inconnu est refusé avec une proposition).

### P3 — Un atelier de départ avec de vrais sons libres (moyen)

**Quoi :** une vingtaine de sons **CC0** (redistribuables, donc livrables avec le programme) : whoosh court et long, clic, pop, impact grave, montée, glitch, cloche, frappe de clavier, ambiance pièce, vent, ville. Chacun comme Impulsion 128 : licence, origine, durée, loudness mesurée, instant de l'attaque, quand l'utiliser. Plus deux ou trois musiques calculées (comme `benchmark/analysis/showreel/son.mjs`) à des tempos différents.

**Gain :** un film complet sonne bien hors ligne, sans clé ni compte.

**Coût :** choisir et écouter les sons (c'est la seule partie qui demande une oreille humaine), écrire les fiches.

### P4 — Une passe « sound designer » à la place des whooshes automatiques (moyen)

**Quoi :** le whoosh à chaque scène est retiré. À la place, une passe calcule la liste des moments qui méritent un son : coupes fortes, `cue`, mots mis en avant (`$voice`), arrivée des chiffres, fin. L'IA (guidée par le skill) choisit un son de l'atelier par moment, au plus 3 à 6 moments forts pour un film court. Le son tombe sur l'image où l'action se voit.

**Gain :** fini l'effet « diaporama » d'un même whoosh répété ; chaque son a une raison. C'est exactement ce que fait le skill de la vidéo 1.

**Coût :** une fonction qui liste les moments (le rendu connaît déjà les durées et les coupes), le skill (fait dans cette branche, voir 5).

### P5 — Des oreilles sans modèle : `check_sound` devient une écoute mesurée (moyen)

**Quoi :** `check_sound` ajoute :

- les **événements datés** : attaques aiguës (whoosh, clic) et graves (impact), comme mesuré sur les deux vidéos ;
- la **synchronisation** : écart en images entre chaque coupe ou `cue` et l'attaque la plus proche ; plus de 2 images d'écart est signalé ;
- l'**écart voix / musique** mesuré dans les pauses de la voix, comparé à la table du skill ;
- les **sections** (le grave qui se retire, qui revient) ;
- **cinq moments à écouter**, nommés avec leur seconde : début, chaque moment fort, fin.

**Gain :** l'IA corrige seule ce qui tombe mal, sans télécharger de modèle. Tout se calcule avec ffmpeg, déjà présent.

**Coût :** une analyse en TypeScript ou en Rust (`ms-analyzer`), quelques tests sur des sons calculés dont on connaît les instants.

### P6 — Voix, musique et ambiances ensemble (moyen)

**Quoi :** `music` et `soundbeds` acceptés avec `audioTrack`. La baisse de la musique sous la voix vise un **écart en dB** (14 à 20 dB sous la voix, 6 à 10 sans voix) au lieu d'un seuil de compresseur fixe. Une section peut retirer le grave de la musique ou la couper, puis la faire revenir (`music { … retrait 15s 27s }` ou une forme à décider).

**Gain :** le mixage de la vidéo 2 devient possible en `.mdsl`, sans préparer le son ailleurs. Aujourd'hui le skill conseille de « mélanger la voix et la musique avant », ce qui sort l'IA de l'outil.

**Coût :** le rendu final (le plus gros morceau de ce plan), le langage, les tests.

### P7 — Les battements et les mots comme données (petit)

**Quoi :** MDE a déjà l'équivalent de Librosa (`analyze_rhythm`) et de WhisperX (`$voice`). Il manque de pouvoir les écrire directement : `$beats.12` (seconde du 12e battement), `$beats.fort.3` (3e coup fort), à côté de `$voice.mot`.

**Gain :** poser une animation ou un son sur un battement sans calcul à la main.

**Coût :** une table de données ajoutée après `analyze_rhythm`.

### P8 — earshot en option (petit pour le brancher, à décider par toi)

**Quoi :** earshot (MIT) ajoute des étiquettes apprises (« clavier », « verre », « foule ») grâce à deux modèles d'écoute, CLAP et AST, environ **1,1 Go à télécharger**, calcul sur processeur, Python 3.10. Il sait aussi rendre des sons à partir d'un catalogue de 922 modèles appris d'enregistrements du domaine public.

**Gain :** une vraie description de ce qu'on entend, au-delà des mesures de P5.

**Coût :** une dépendance Python lourde dans un programme qui vise Rust et le hors-ligne simple. Je propose P5 d'abord ; si tu choisis earshot, on l'adopte entièrement pour l'écoute, comme tu le demandes, au lieu de garder les deux.

### Ordre conseillé

1. **P1** (mastering) : petit, et tous les films en profitent tout de suite.
2. **P2 + P3** (atelier sonore utilisable et rempli) : ensemble, sinon P2 n'a rien à poser.
3. **P4** (passe sound designer, fin des whooshes automatiques).
4. **P5** (écoute mesurée) : elle vérifie P1 à P4.
5. **P7**, puis **P6**, puis la décision sur **P8**.

## 4. Faire que l'atelier serve vraiment

Aujourd'hui l'IA ignore l'atelier pour le son pour trois raisons : il est presque vide (un son), un son d'atelier ne peut pas être posé sur un moment, et rien ne lui rappelle de chercher. Les remèdes :

1. **Remplir** (P3) : des sons livrables, mesurés, avec une fiche qui dit quand les utiliser.
2. **Rendre posable** (P2) : `atelier_use` d'un son renvoie la ligne `.mdsl` à coller.
3. **Proposer au bon moment** : `project_create` renvoie déjà les notes proches de l'idée ; il y ajoute les sons et la musique proches du ton du film, avec leur ligne.
4. **Vérifier** : la vérification du film signale un film avec voix sans aucun moment sonore, un `cue` vers un son inconnu (avec le son de l'atelier le plus proche), et un effet calculé là où l'atelier a un enregistrement du même nom.
5. **Apprendre** : après le rendu, `atelier_feedback` sur chaque son utilisé ; un son trouvé sur Openverse ou fait pour le film est rangé avec `atelier_save` (kind `son`), sa licence, sa mesure et l'instant de son attaque.
6. **Le skill le dit** : la passe son commence par `atelier_search` avec `kind: "son"` (fait dans cette branche).

## 5. Les skills qui parlent de son

| Source | Ce qu'on en prend pour le skill `mde` |
| --- | --- |
| `.agents/skills/mde/references/son.md` | La base : ordre, niveaux, vérification. Réécrite. |
| `.agents/skills/media-use/audio/references/sfx.md` (HyperFrames) | Openverse d'abord, licences **CC0 et CC BY seulement**, crédit écrit, noms concrets (« verre qui casse », pas « son dramatique »), limites de 20 recherches par minute et 200 par jour. |
| `.agents/skills/media-use/audio/references/bgm.md` | La musique suit l'arc du film : tension puis détente, montée pour une liste d'avantages. |
| `packages/mde-render/sfx/manifest.json` | Les conseils de placement de chaque effet (laisser la queue d'un glitch déborder sur le plan suivant). |
| Vidéo 1 (skill sound designer) | La passe : liste des moments, un vrai son par moment, sur l'image exacte, note de synchronisation, d'équilibre et de volume, cinq moments à écouter. |
| Vidéo 2 | La musique qui se retire pour une section et revient ; les battements et les mots comme repères. |

Fait dans cette branche :

- `references/son.md` réécrit : sources dans l'ordre (atelier, bibliothèque du programme, Openverse, calcul), volumes cibles par destination, réseaux sociaux, ce que le rendu fait réellement aujourd'hui.
- `references/son-design.md` (nouveau) : la passe sound designer pas à pas, avec la liste de vérification et les cinq moments à écouter.
- `references/atelier.md` : une section sur les sons de l'atelier.
- `SKILL.md` : la ligne de la table pointe vers les deux pages.

Chaque page reste sous 9 000 octets (test `packages/mde-core/src/__tests__/skill.test.ts`).

## 6. Ce qui n'a pas été vérifié

- Personne n'a **écouté** les deux vidéos : le timbre de la voix, le style de la musique et la nature exacte de chaque effet ne sont pas connus ; seules leurs mesures et leurs instants le sont.
- Le nom de la bibliothèque de la vidéo 1 est flouté ; Openverse est déduit de sa description. Le nom du skill sound designer n'apparaît pas.
- earshot a été lu sur sa page de présentation, pas installé ni essayé.
- Aucun film MDE n'a été rendu pour cette étude : les défauts du rendu viennent de la lecture du code.

## 7. Ce qui est fait dans la 0.7.1 (mesuré)

Film témoin : 4 scènes coupées, 15 s, voix réelle, musique `impulsion-128` à 0,11. Même film rendu avec la 0.7.0, puis avec la 0.7.1 (`genre reseau`, six `cue` vers des sons de l'atelier, placés au coup de chaque son).

| Mesure | 0.7.0 | 0.7.1 |
| --- | --- | --- |
| Volume du film | −21,3 LUFS | −14,2 LUFS |
| Crête | −5,3 dBFS | −1,4 dBFS |
| Écart de volume (LRA) | 4,1 LU | 4,3 LU |
| Durée image / son | 15,083 / 15,125 s | 15,083 / 15,083 s |
| `cue` écrit dans le film | perdu (chemin scène par scène) | joué |
| Sons ajoutés seuls | un whoosh à chaque coupe, coup 2,3 s après | aucun |

Mesuré aussi : la première version du mastering (gain puis limiteur échantillon) donnait −13,2 LUFS et 0,0 dBFS sur ce film, après l'encodage AAC. Le mastering passe donc en deux passes `loudnorm`, crête vraie sous −1,5 dBTP avant l'encodage.

Pas réglé : la musique reste à environ 10 dB sous la voix, pour 14 à 20 dB conseillés. `check_film_sound` le dit avant le rendu ; la correction reste au film (volume de la musique, ou `ducking`).

Non vérifié ici : les appels réels à Openverse, Wikimedia Commons et ElevenLabs (bloqués dans cet environnement ; la logique est testée sans réseau), et l'écoute des films par une oreille humaine.

## 8. MDE face aux autres outils

| Outil | Ce qu'il fait pour le son | Ce que MDE fait |
| --- | --- | --- |
| Premiere Pro (sept. 2026) | Enhance Audio (nettoie la voix), Dynamic Auto Ducking, Generate Sound Effects, Generate Soundscape et Generate Music (bêta), Loudness Match | Volume final par genre, ducking `clipAudio`, `sound_make` pour un effet, sons sur un mot ou un temps. Pas encore : nettoyer une voix, une ambiance tirée de l'image |
| CapCut | Ducking automatique, effets par IA, détection des temps de la musique | `$beat.n`, `$voice.mot#n`, vérification avant rendu. CapCut ne vérifie pas un son près d'une coupe |
| Remotion `@remotion/sfx` | 31 effets normalisés à −3 dB de crête, posés à la main | Catalogues libres sans limite, atelier mesuré (volume, coup), volume du film entier ramené à une cible |
| ElevenLabs | Effets et voix générés, MCP hébergé | `sound_make` l'utilise avec la clé de la personne |
| earshot (MIT) | 20 outils MCP qui écoutent un son (modèles CLAP et AST, 1,1 Go) | `check_sound` mesure sans modèle. earshot reste à essayer pour juger un son « à l'oreille » |
| HyperFrames (skill media-use) | Openverse CC0/CC BY, voix Kokoro ou ElevenLabs, musique générée | Même source Openverse, plus Commons, l'atelier, les crédits écrits par le rendu |

Ce que MDE peut dépasser : aucun de ces outils ne relie un son à un mot de la voix dans un fichier texte que l'IA écrit, ni ne refuse un film avant le rendu pour un son mal placé. C'est le point fort à garder.

Ce qui manque encore pour égaler Premiere : nettoyer une voix enregistrée, une ambiance tirée de l'image, et une musique générée.

## 9. Intégrations

Faites : Openverse et Wikimedia Commons (`sound_find`, `sound_keep`), ElevenLabs pour les effets (`sound_make`), douze genres (`son-genres.md`).

Proposées, à décider :
- Le MCP hébergé d'ElevenLabs pour les voix (offre gratuite de 10 000 crédits par mois), à brancher dans l'application et non dans MDE.
- earshot pour écouter un son avec un modèle, en option, car il pèse 1,1 Go.
- Kokoro pour une voix locale et gratuite.
- Une clé Freesound n'apporte rien de plus : Openverse couvre déjà Freesound.
