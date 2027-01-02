# Du JSON au langage MDE

> **Mis à jour le 29 décembre 2026 : `film.mdsl` est le seul format de film.** Le JSON est refusé, `film.json` est un fichier interne que le programme fabrique, et `mde-lang decompile` est retiré : tous les films du dépôt ont été convertis une dernière fois, et vérifiés identiques. `words.rs` valide aussi les couleurs (`color` / `toColor` : `#hex`, `rgb(...)`/`hsl(...)`/`var(...)`, noms CSS ou `$référence`, code `invalid-color`) et les tests de skills refusent tout bloc `json` de film. En `0.7.1`/`0.7.3`, les calques 3D (`scene-3d` / `scene-hdr`) utilisent `schemas/mdsl-words.txt` (100 % anglais), le bloc `shake`, l'unité `dB`, `direction.loudness`, et `cue` accepte un son d'atelier ou un chemin `./...` avec `volume` et `pitch`. En `0.7.8`, `direction.stylePreset` (`mots_cles`, `editorial`, `podcast`, `annonce`, `cinetique`, `karaoke`), les calques `text-overlay` / `scene-layout` et `autoUv` (`auto_uv`) sur `object` sont ajoutés dans `schemas/mdsl-words.txt` et validés dans `words.rs`, ainsi que cinq blocs optionnels sous `[scene3d]` (`proof`, `procedural`, `physics`, `materialBsdf` → `material_bsdf`, `hdrPost` → `hdr_post`). Ce qui suit raconte comment le langage est né ; les passages qui disent « le JSON reste accepté » ne sont plus vrais.

Écrit le 29 décembre 2026, sur la branche `dsl-mde`. Analyse de `mde.json`, puis le langage qui le remplace à l'écriture sans rien changer pour les moteurs. Tout ce qui est marqué **fait** est codé et testé ; le reste est proposé.

## En bref

- **Fait :** un langage texte, `film.mdsl`, compilé en Rust (`crates/ms-mde-lang`, aucune dépendance) en `film.json`. Tous les moteurs continuent de lire `film.json` : rien ne change pour le rendu.
- **Les forces du JSON sont gardées par construction :** tout `film.json` est déjà un `film.mdsl` valide, et l'outil de migration réécrit n'importe quel `film.json` en texte MDE qui redonne exactement le même film. Vérifié sur les 16 films du dépôt (mesuré, test `corpus.rs`).
- **Les faiblesses sont comblées :** valeurs nommées, modèles réutilisables, boucles, conditions, unités, calculs, commentaires, texte de plusieurs lignes, et des erreurs en français avec la ligne, la colonne et la correction proposée.
- **Mesuré sur NEXORA :** 12 613 caractères de JSON deviennent 7 567 caractères de MDE (−40 %, sans commentaires ni indentation), et l'appareil photo, décrit deux fois dans le JSON, l'est une seule fois. Le texte se compile en un film identique au JSON d'origine (test `nexora_reecrit`).
- **Pas encore mesuré :** le nombre de jetons et le taux de réussite avec de vraies IA, modestes et avancées. C'est l'essai 1 du protocole, plus bas.

Les fichiers du langage portent l'extension `.mdsl`, choisie le 29 décembre 2026 : `.mde` est déjà prise par Microsoft Access et Archicad, et `.mdsl` n'apparaît dans aucune base d'extensions consultée.

## 1. Ce qu'est `mde.json` aujourd'hui

Trois formats JSON vivent dans le dépôt :

| Format | Fichier | Rôle |
| --- | --- | --- |
| `mde/v5` | `film.json`, `*.mde.json` | **Le format principal** : scènes, calques, `scene-3d`, `scene-hdr`. C'est celui que la méthode `mde` fait écrire. |
| `mde/v9` | `film.json` du film à voix | Documentaire guidé par la voix (actes, séquences, beats). |
| `mde/v6`, `mde/v7` | `storyboard.mde.json` | Anciens storyboards à mises en page. |

Le langage vise `mde/v5` : ses raccourcis (`scene`, `layer`, `object`…) en suivent la forme. Les deux autres formats passent aussi, dans la forme générale du langage, sans raccourci dédié (voir « Suite »).

## 2. Les forces de `mde.json`, à garder

| # | Force | Pourquoi elle compte |
| --- | --- | --- |
| F1 | **Toutes les IA connaissent JSON** | Aucune IA n'a à apprendre la syntaxe ; les modèles modestes savent produire du JSON valide, souvent avec un mode dédié. |
| F2 | **Un seul format lu partout** | Le moteur 3D Rust, le moteur web TypeScript, les validateurs, le MCP, le portail et le cache lisent le même fichier. |
| F3 | **Déclaratif** | Le fichier dit ce qui se voit, le moteur décide comment. D'où le cache par scène et un rendu identique d'une fois à l'autre. |
| F4 | **Un vocabulaire de métier** | `sol`, `objets`, `matiere`, `cles`, `lieu` : les mots d'un réalisateur, en français. |
| F5 | **Des raccourcis puissants** | `lieu`, `repete`, `$assets.x`, `$data.x`, `$voice.mot` disent beaucoup en un mot. |
| F6 | **Un refus clair des noms inconnus** | Les validateurs refusent un réglage inconnu avec la liste des bons. |
| F7 | **Facile à modifier par morceaux** | `project_write` avec `edits` ne remplace que les mots qui changent. |
| F8 | **Extensible sans casser** | Une clé nouvelle ne gêne pas les anciens films. |

## 3. Ses faiblesses, à combler

| # | Faiblesse | Exemple mesuré dans le dépôt |
| --- | --- | --- |
| W1 | **Verbeux** | Guillemets, virgules et accolades partout. Trois niveaux (`layers` → objet → `props`) pour dire « un calque ». |
| W2 | **Aucune réutilisation** | NEXORA décrit deux fois le même appareil photo, environ 4 000 caractères copiés. Une correction doit être faite deux fois. |
| W3 | **Aucun calcul** | Les quatre lampes de NEXORA sont écrites à la main, avec des positions comme `0.6576093065034891` calculées ailleurs. |
| W4 | **Aucune unité** | Secondes, mètres et degrés sont implicites ; le nom `durationSec` porte l'unité à la place du nombre. |
| W5 | **Aucun commentaire** | Impossible d'expliquer un choix dans le fichier même. |
| W6 | **Des erreurs sans ligne** | `JSON.parse` dit « position 4321 », les validateurs donnent un chemin (`scenes[2].layers[0]`), pas une ligne. |
| W7 | **Fragile** | Une virgule en trop refuse tout le fichier, une erreur à la fois. Une clé donnée deux fois passe sans bruit : la dernière gagne. |
| W8 | **Le code dans une chaîne** | Le WGSL tient sur une ligne, avec ses `\n` échappés. |
| W9 | **Rien de commun entre films** | Ce qui se répète d'un film à l'autre est copié. |
| W10 | **Pas de valeur par défaut** | `narrationMode` et `transition` sont répétés dans chaque scène. |

## 4. Faisable, et comment sans risque

**Oui, et sans toucher aux moteurs.** Le langage se compile en `film.json`, exactement le format d'aujourd'hui. C'est la règle de [mde-langage.md](mde-langage.md) : « un projet d'aujourd'hui doit donner la même image demain ».

- **Le noyau est en Rust**, comme voulu : `crates/ms-mde-lang`, environ 3 900 lignes, sans aucune dépendance. Mesuré sur la machine distante (4 cœurs), pas sur ton PC : le programme se construit en 2 s, et un film de 173 Ko se compile en 6 ms environ.
- **Le premier risque est connu** : les IA ne connaissent pas encore ce langage. Trois parades sont en place. Le JSON reste accepté tel quel (F1 n'est jamais perdu). La syntaxe reste proche du JSON. Chaque erreur dit quoi écrire à la place. Il reste à mesurer, avec de vraies IA, que la réussite ne baisse pas (essai 1).
- **Sans ton PC :** tout ce qui est ici a été écrit et vérifié sur une machine distante (compilation, tests, aller-retour des 16 films). Le rendu vidéo, lui, n'a pas été lancé : il dépend de ton PC. Comme le langage produit le même `film.json`, le rendu ne peut pas changer ; seul le passage complet par Motion Studio reste à essayer chez toi.

## 5. Le langage

### Les principes

1. **Un sur-ensemble de JSON.** Un `film.json` est un `film.mdsl` valide. Les habitudes du JSON passent : deux-points, virgules, guillemets.
2. **Des mots du langage en anglais, les mêmes clés que `film.json`.** `scene`, `layer`, `object`, `swarm`, `light`, `waypoint`, `keyframe`, `let`, `template`, `include`, `for`, `if`, `else`, `default`, `import` sont en anglais (demandé le 29 décembre 2026). Les réglages gardent leur nom de `film.json`, car les moteurs les lisent ainsi : `sol`, `objets`, `durationSec` restent eux-mêmes.
3. **Une instruction par ligne.** `clé valeur`. Plusieurs valeurs à la suite font une liste : `position 0 1.6 7`.
4. **Des raccourcis selon l'endroit.** `scene` au premier niveau, `layer` dans une scène, `object` dans un calque 3D, `keyframe` dans un objet.
5. **Le résultat est toujours `film.json`.** Le langage ne décide rien du rendu.

### Le même film, en JSON puis en MDE

```json
{ "$schema": "mde/v5", "schemaVersion": "5.0.0", "title": "Ma première vidéo",
  "scenes": [{ "id": "boule", "title": "La boule tombe", "durationSec": 4, "narrationMode": "silent",
    "layers": [
      { "use": "scene-3d", "props": { "sol": "studio", "vue": { "position": [0, 1.6, 7], "regard": [0, 1.3, 0] },
        "objets": [{ "forme": "sphere", "matiere": "laque",
          "cles": [{ "a": 0, "position": [0, 5, 0] }, { "a": 0.6, "position": [0, 0, 0], "elan": "lance" }] }] } },
      { "use": "./titre.tsx", "de": 0.8, "props": { "texte": "Bonjour" } } ] }] }
```

```mde
mde 5
title "Ma première vidéo"

scene boule "La boule tombe" 4s {
  narrationMode silent
  layer scene-3d {
    sol studio
    vue { position 0 1.6 7, regard 0 1.3 0 }
    object sphere {
      matiere laque
      keyframe 0s { position 0 5 0 }
      keyframe 600ms { position 0 0 0, elan lance }
    }
  }
  layer ./titre.tsx { de 0.8s, texte Bonjour }
}
```

### Ce que le langage ajoute

| Faiblesse | Ce qui la comble | Exemple |
| --- | --- | --- |
| W1 | Mots sans guillemets, listes sans crochets, raccourcis | `layer image { src $assets.rue }` |
| W2, W9 | `let`, `template` / `include`, `import` | `template titre(texte, couleur = "#fff") { … }` puis `include titre { texte Bonjour }` |
| W3 | `for`, `if` / `else`, calculs entre parenthèses | `for angle in [45, 135, 225, 315] { … position (0.93 * sin($angle)) 0.169 0 }` |
| W4 | Unités converties et vérifiées | `4s`, `600ms`, `1.5min`, `20cm`, `90deg`, `1.57rad` ; `durationSec 4m` est signalé |
| W5 | Commentaires | `// …` et `/* … */` |
| W6 | Erreurs situées, et une carte de chaque valeur vers sa ligne | `film.mdsl:3:30: erreur [unknown-name] $titre n'est pas défini` + `aide : vouliez-vous dire « $titres »` |
| W7 | Toutes les erreurs d'un coup, et un doublon est une erreur | `fps 30` puis `fps 24` : « « fps » est déjà donné dans ce bloc » |
| W8 | Le code s'écrit tel quel entre accents graves, sur une ligne ou en bloc indenté avec le film | voir « Le code dans le film » |
| W10 | `default scene { … }` et `default layer <use> { … }` | une ligne remplace la même clé répétée dans chaque scène |

### Le code dans le film

`mde.json` accepte du code de plusieurs façons. Toutes passent dans le langage, sans changement pour les moteurs :

| Dans `film.json` | Dans `film.mdsl` |
| --- | --- |
| Un composant à soi : `"use": "./enseigne.tsx"` | `layer ./enseigne.tsx { … }` |
| Une page entière : `"customHtmlRef": "./scene.html"`, ou `"customHtml"` | `customHtmlRef ./scene.html`, ou le HTML en bloc |
| Une forme ou une lumière en WGSL : `"code": "./creature.wgsl"`, ou le code sur une ligne avec des `\n` | `code ./creature.wgsl`, ou le code en bloc |
| Du CSS : `"style"` | `style "…"` |
| Le code qu'un composant montre à l'écran (`code-qui-s-ecrit`) | le code en bloc |

Un bloc s'ouvre par des accents graves en fin de ligne et se ferme par les mêmes, seuls sur leur ligne. Le retrait de la ligne de fermeture est ôté de chaque ligne : le code garde sa propre indentation, au caractère près.

````mde
swarm traits {
  code ```
    fn shape(k: f32, s: f32, t: f32) -> vec3f {
      return vec3f(cos(s * TAU), (k - .5) * .4, sin(s * TAU));
    }
    ```
}
````

Un code qui contient lui-même des accents graves, comme le JavaScript, s'ouvre et se ferme avec un accent grave de plus que sa plus longue suite ; la migration choisit ce nombre seule. Le langage n'exécute jamais ce code : il le passe tel quel à `film.json`, et le moteur vérifie le WGSL avant le rendu. `import` ne lit que des fichiers du dossier du film.

**Une limite voulue.** Un calcul entre parenthèses est fait à la compilation. Une formule que le moteur calcule à chaque image (`sin(t * 3.)`) reste un texte entre guillemets, comme aujourd'hui ; écrite entre parenthèses, l'erreur le dit. Le moteur saura les lire à l'étape 2 de [mde-langage.md](mde-langage.md).

La référence complète, écrite pour les IA, est [film-mdsl.md](../../.agents/skills/mde/references/film-mdsl.md).

## 6. Les trois étapes demandées

### Étape 1 : atteindre les forces (fait)

| Force | Comment elle est atteinte | Preuve |
| --- | --- | --- |
| F1 | Le JSON est accepté tel quel | test `a_json_film_is_already_a_mde_text` ; les 16 films du dépôt se compilent identiques au `JSON.parse` de Node, et NEXORA ressort au caractère près (vérifié à la main) |
| F2 | La sortie est toujours `film.json` | aucun moteur modifié |
| F3, F4, F8 | Les clés de `film.json` restent les mêmes | le langage n'en invente aucune |
| F5 | `$assets`, `$data`, `$voice` passent tels quels | test `quoted_words_stay_text` |
| F6 | Les validateurs de toujours tournent sur le `film.json` produit | `validate-mde.mjs` donne le même rapport pour `ma-video.mde.json` et sa version `.mdsl` (vérifié à la main) |
| F7 | `edits` marche sur `film.mdsl`, un texte comme un autre | `project_write` accepte `film.mdsl` |
| Migration | `mde-lang decompile` réécrit un `film.json` en texte, et vérifie lui-même qu'il redonne le même film | test `every_film_of_the_repository_comes_back_identical` |

### Étape 2 : combler les faiblesses (fait)

Le tableau de la partie 5. Chaque point a son test dans `crates/ms-mde-lang/tests/langage.rs`.

### Étape 3 : aller plus loin (fait en partie)

- **Fait :** `default`, `if` / `else`, `import` (limité au dossier du film), une carte de chaque valeur vers sa ligne (`--map`), les unités vérifiées selon la clé, la trigonométrie en degrés comme les angles du film.
- **Fait :** le MCP. Une IA écrit `film.mdsl` avec `project_write` ; Motion Studio le compile en `film.json` (route `/api/langage/compile`) et répond avec les erreurs ligne par ligne. Écrire `film.json` à la main quand `film.mdsl` existe est refusé, pour ne pas perdre la modification au prochain passage.
- **Fait :** `render-artistique.mjs` et `validate-mde.mjs` acceptent un `.mdsl` directement.
- **Fait :** deux avertissements pour les petites IA : `unquoted-words` (`texte Bonjour le monde` donne une liste) et `english-only` (`objet` au lieu de `object`). Le guide `film-mdsl.md` commence par « Start here », un film à copier et huit règles, testé (`the_film_of_the_guide_compiles_without_warning`). Une extension VS Code colore les fichiers `.mdsl` : [editors/vscode-mdsl](../../editors/vscode-mdsl).
- **Fait (29 déc., pensé pour les IA) :** les paramètres typés (`template carte(titre: text, duree: time 1s..8s = 3s, ton: neon|papier = neon)`) et `extern ./titre.tsx { … }` qui décrit les props d'un composant, vérifiées sur chaque `layer` ; les avertissements `unused` ; `mde-lang explain <code>`, aussi envoyé avec chaque erreur par Motion Studio ; `..$base` et `match` ; les promesses de la personne dans `film.promises.mdsl`, vérifiées à chaque compilation et que le MCP refuse d'écrire. Tests : `crates/ms-mde-lang/tests/ia.rs`.
- **Fait (29 déc., après l'essai sur le PC) :** les messages existent en français et en anglais (`--lang en`, la variable `MDE_LANG`, ou `lang` dans `/api/langage/compile`). Chaque message s'écrit une fois en français là où la faute est trouvée ; `anglais.rs` porte sa traduction, et un test lit les sources et refuse un message sans traduction. Le MCP demande l'anglais. `mde-lang check --json` répond sur la sortie standard. La valeur écrite après « = » dans un `extern` arrive au composant.
- **Fait (29 déc.) :** une retouche faite dans la fenêtre n'est pas perdue. La fenêtre écrit `film.json` ; à la compilation suivante, le MCP compare avec ce qu'il avait produit (`tmp/film.mdsl.json`), n'écrit rien par-dessus, et donne à l'IA la liste des changements à reporter dans `film.mdsl`.
- **La suite** (plan de fusion, ce que Rattle et Rust peuvent encore apporter, un rendu en Rust) : [mde-dsl-suite.md](mde-dsl-suite.md).
- **Fait :** les README (anglais et français) montrent un `film.mdsl` complet. Le test `the_examples_of_the_readme_compile` les compile à chaque contrôle, sous Linux comme sous Windows, pour que la vitrine ne mente pas.

## 7. Mesures

Mesuré le 29 décembre 2026 avec `mde-lang mesure`, en caractères, avec les mots du langage en anglais. Le texte MDE est celui que produit la migration automatique, sans modèle ni boucle : c'est le gain le plus faible.

| Film | JSON compact | MDE, sans indentation | Écart |
| --- | --- | --- | --- |
| `examples/premiere-video` | 626 | 454 | −27 % |
| `examples/losange-cube` | 594 | 430 | −28 % |
| `examples/le-chemin-de-l-eau` | 3 352 | 2 635 | −21 % |
| `examples/visite-des-effets` | 4 940 | 3 986 | −19 % |
| `examples/visite-3d` | 1 773 | 1 470 | −17 % |
| NEXORA, migration automatique | 12 613 | 11 251 | −11 % |
| **NEXORA, réécrit avec modèle et boucle** | 12 613 (tel qu'écrit) | 7 567 | **−40 %** |
| Les 16 films | 181 488 | 161 376 | −11 % |

Contre le JSON tel qu'il est écrit dans le dépôt, indenté, l'écart est bien plus grand (364 601 caractères contre 219 192 avec l'indentation). En jetons, ce sont des **estimations** : l'essai 1 les mesurera avec chaque modèle.

## 8. Ce qui n'a pas été vérifié

- **Le rendu vidéo.** Pas lancé : il dépend de ton PC. Le langage produit le même `film.json`, donc la même image ; le passage `film.mdsl` → MCP → Motion Studio → vidéo reste à essayer chez toi.
- **La route `/api/langage/compile` avec Motion Studio lancé.** Sa réponse est testée, pas l'appel HTTP réel depuis le MCP.
- **La compilation Windows.** Le code n'utilise que la bibliothèque standard ; le pipeline GitHub le dira.
- **Les IA.** Ni les jetons réels ni le taux de réussite des modèles modestes n'ont été mesurés.

## 9. Artistique en Rust (en cours)

Le langage vérifie aussi le film comme le rendu le fera : 25 des 27 règles de `packages/artistique/src/validate.ts` sont portées dans `crates/ms-mde-lang/src/artistique/`, avec les mêmes codes, et chaque problème arrive à la ligne du `film.mdsl` (`mde-lang check`, `/api/langage/compile`, `at` dans la réponse du MCP). Le TypeScript décide encore ; un test compare les deux sur les mêmes films. L'état, ce qui reste et les pièges : [artistique-rust.md](artistique-rust.md).

## 10. Suite proposée

1. **Essai 1, avant d'aller plus loin** : les dix tâches du protocole (créer une scène, corriger une erreur, modifier un long film…), en JSON et en MDE, avec un modèle modeste, un intermédiaire et un avancé, cinq fois chacune. Adopter le MDE par défaut s'il réduit les jetons d'au moins 25 % sans baisser la réussite d'aucun modèle.
2. **Les formules du moteur** (étape 2 de [mde-langage.md](mde-langage.md)) : une syntaxe `= sin(t * 3.)` qui reste un texte pour `film.json`, mais vérifiée à la compilation.
3. **`garantit`** (étape 7) : les promesses sur l'image, écrites dans le langage.
4. **L'atelier en `.mdsl`** : un modèle sauvegardé s'importe d'un film à l'autre avec `import`.
5. **Des raccourcis pour le film à voix `mde/v9`** : `acte`, `sequence`, `beat`.
6. **Un éditeur** : coloration et erreurs en direct dans VS Code et dans la fenêtre de Motion Studio.

## 11. Tout en anglais (0.7.2)

Depuis la 0.7.2, `film.mdsl` s'écrit entièrement en anglais : les mots du langage, mais aussi les réglages et leurs valeurs (`ground studio`, `material lacquer`, `place bottom-left`, `from 1s`, `layer background`, `asset … model`). `film.json` garde les noms des moteurs, qui sont internes.

- La table unique est `schemas/mdsl-words.txt`. `crates/ms-mde-lang/src/words.rs` la lit et traduit après la compilation (calques, calques intégrés `background`, `image`, `video`, réglages et valeurs de `scene-3d`/`scene-hdr`, types d'`asset`), puis met la carte des lignes à jour pour que chaque erreur du moteur retombe sur sa ligne. `packages/artistique/src/mdsl.ts` fait l'inverse quand le programme écrit un `film.mdsl`.
- Un nom français est une erreur (`english-only`) qui donne le mot anglais. Un réglage ou une valeur inconnus sont refusés avec la liste (`unknown-setting`, `unknown-value`). Pas d'alias gardé : c'est la règle de la personne, adopter la nouvelle technologie entièrement.
- Les codes d'erreur sont anglais (`duplicate`, `unknown-name`, `promise-broken`…). Les messages suivent toujours `--lang`.
- Vérifié : chaque film du dépôt réécrit en anglais donne exactement le même `film.json` qu'avant ; un test compile chaque bloc `mdsl` des skills ; un test TypeScript écrit un film en anglais et le recompile à l'identique.
- Reste en français, hors du langage : les noms et réglages des composants de l'atelier (`grand-chiffre`, `presentateur`, `couleur`…), les dossiers d'un projet (`medias/`, `donnees/`, `voix/`) et les props reçues par un composant (`duree`, `temps`). Les changer touche le code des composants et le rendu : c'est une étape à part. (Les symboles WGSL du moteur 3D sont désormais uniquement en anglais : `fn shape`, `fn shade`/`fn light`, `TAU`, `hash3` ; les anciens noms français `fn forme`, `fn eclaire`, `TOUR`, `hasard3` sont refusés.)

## 12. Genres sonores en anglais (0.7.4)

- `direction { genre … }` est déclaré dans `schemas/mdsl-words.txt` (`[direction]` / `[values genre]`) et vérifié par `crates/ms-mde-lang/src/words.rs` : `tutorial`, `product`, `ad`, `social`, `documentary`, `story`, `music-video`, `data`, `lesson`, `trailer`, `event`, `ambient`.
- Aucun alias français (`tuto`, `pub`, `cours`…) n'est accepté : une valeur inconnue produit une erreur `unknown-value` à sa ligne, avec la liste des genres valides en suggestion.

## 13. Ergonomie 3D, pistes son et unités musicales (0.7.6)

- Nouveaux mots de `schemas/mdsl-words.txt` sous `[object]` : `anchor` (`bottom` / `center`), `pivot`, `plane` (`xz` / `xy`) et `holes`.
- `default object { grounded false }` injecte des valeurs par défaut à chaque `object` d'une scène `scene-3d`/`scene-hdr`.
- Raccourci `swarm { shape ./path.wgsl }` compilé vers `shape: "code"` + `code: "./path.wgsl"`.
- Unités musicales `b` / `beat` converties en secondes à partir du `bpm` de la scène ou de `direction.bpm`.
- `soundbeds` accepte `start`, `end`, `fadeIn`, `fadeOut` et `loop`.

## 14. Un réglage de direction inconnu est refusé (0.7.7)

- `direction` n'accepte que les réglages que les moteurs lisent (`words::DIRECTION`) : `images 30` est une erreur `unknown-setting` à sa ligne, avec le réglage le plus proche (`fps`).
- Les sons de l'atelier de départ n'ont plus qu'un nom, anglais (`sub-seismic-impact`, `tension-riser`…) : l'ancien nom français est un son inconnu.

## 15. Primitives 2D et 3D de la 0.7.7 exposées dans MDSL

- `schemas/mdsl-words.txt` câble toutes les primitives 2D et 3D de `0.7.7` vers les clés exactes des moteurs :
  - 3D (`ms-scene`) : `ior` sur `[object]` et `[material]`, `maskBehind` → `mask_behind` et `shutterAngle` → `shutter_angle` sur `[scene3d]`, `shutterAngle` → `shutter_angle` sur `[view]`.
  - 2D (`ms-2d`) : `group` ajouté à `[values use]` avec son bloc `[group]` (`x`, `y`, `scale`, `rotate`, `opacity`, `from`, `to`, `staggerSec` → `stagger_sec`, `anim`, `children`), `split` / `staggerSec` / `anim` sur `[text]`, `cornerRadius` → `corner_radius` / `d` / `anim` sur `[shape]`, `anim` sur `[image]`.
- `scripts/render-artistique.mjs` (`canRenderScenePureRust2D`, `buildMs2dFrameSpec`, `resolveMs2dImagePaths`) accepte et mappe `group`, `anim`, `split`, `stagger_sec`, `corner_radius` et `d` sur le chemin rapide Rust `ms-2d` (zéro Chromium), en conservant les indices exacts des enfants lors d'un `stagger_sec` non nul.
