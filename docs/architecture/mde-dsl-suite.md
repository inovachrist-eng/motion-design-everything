# Le langage MDE : la suite

Écrit le 29 décembre 2026, à la demande de la personne. Quatre parties : le plan pour fusionner `dsl-mde` avec la branche de travail, ce que Rattle et Rust peuvent encore apporter au langage, une étude sur un rendu en Rust, et une étude sur le SDK Artistique (`packages/artistique`). **Les parties 3 et 4 sont des propositions : rien n'y est codé.** De la partie 2, l'ordre proposé a été codé le jour même, à la demande de la personne (voir « Fait le 29 décembre »). Le langage lui-même est décrit dans [mde-dsl.md](mde-dsl.md).

## 1. Fusionner `dsl-mde` et `fix/v0.5.1-overhaul`

Les deux branches partent du même commit de `main` (`a0ad4be`). La branche de travail a 13 commits et touche 301 fichiers ; `dsl-mde` en touche une trentaine. Onze fichiers sont changés des deux côtés.

**Essai fait le 29 décembre**, à part, sans rien envoyer : fusion de `dsl-mde` dans une copie de `fix/v0.5.1-overhaul`.

| Fichier | Ce qui se passe | Comment résoudre |
| --- | --- | --- |
| `crates/ms-api/src/lib.rs` | Conflit : la branche de travail retire `mod portal;`, `dsl-mde` ajoute `mod langage;` à côté | Garder `mod langage;` seul. La ligne `.merge(langage::routes())` se fusionne seule, à côté de la nouvelle réponse `elsewhere` |
| `README.md`, `README.fr.md` | Conflit : la branche de travail retire l'ancien portail ; `dsl-mde` réécrit tout le README | Garder la version de `dsl-mde`, puis y appliquer ce que la branche de travail a changé : plus de ligne `portail/`, plus de phrase sur ses types, `cargo run -p ms-app --example ouvre -- --donnees tmp/essai` à la place de `start-dev.ps1`, plus de `npm run build:portail`, le schéma sans « Portail », et le workflow **Rapide** à côté de **Pipeline** |
| `.agents/skills/mde/SKILL.md`, `Cargo.toml`, `Cargo.lock`, `crates/ms-api/Cargo.toml`, `docs/ARCHITECTURE.md`, `docs/MCP_SPECIFICATION.md`, `docs/doc-map.json`, `scripts/render-artistique.mjs` | Fusion automatique | Relire `doc-map.json` : la règle « Portail Frontend » disparaît, la règle « MDE Language » reste |

**Après la résolution, à l'essai** : `cargo test -p ms-api -p ms-mde-lang` passe (ms-api 4 tests, langage 14 tests à ce moment-là, corpus 2) ; les tests du serveur MCP passent, sauf deux qui échouaient seulement à cause de la copie de travail (dossier `node_modules` relié depuis ailleurs, donc « en dehors du projet »). Non fait : `cargo clippy` et `cargo test` sur tout l'espace de travail, la fenêtre lancée, un rendu.

**Ordre proposé**, quand la personne le demande :

1. Finir la branche de travail et la fusionner dans `main` en premier : c'est la plus grosse.
2. Mettre `main` dans `dsl-mde`, résoudre les trois conflits comme dans le tableau, lancer les quatre contrôles de `CLAUDE.md`.
3. Le pipeline complet tourne sur la pull request n° 10 ; elle se fusionne ensuite.

Dans l'autre ordre, les trois mêmes conflits se résolvent de la même façon.

## 2. Ce que Rattle et Rust peuvent encore apporter

### Ce qui est déjà pris

De Rattle ([mde-langage.md](mde-langage.md)) : une scène promet ce qui doit se voir (`garantit`, étape 7, pas encore codé), une erreur donne la cause et une correction, on ne vérifie que ce qui a changé, et l'IA corrige l'image, jamais la règle. De Rust : des erreurs avec la ligne, la colonne, un repère sous la faute et une aide ; des codes stables (`doublon`, `nom-inconnu`) ; une version en tête de fichier (`mde 5`) ; les unités vérifiées.

### Ce que Rattle apporte d'autre

Rattle est un langage proche de Rust où une fonction déclare ce qu'elle exige (`requires`) et ce qu'elle garantit (`ensures`), vérifié avant l'exécution. Les spécifications et les preuves sont rangées à part, pour qu'un agent travaille sur la preuve sans toucher à la promesse. Le code étranger (C, Rust) est appelé avec des contrats supposés, écrits dans un fichier `.axioms`.

| Idée de Rattle | Dans MDE | Ce que ça donne |
| --- | --- | --- |
| **`requires` : ce qu'une fonction exige** | Des paramètres typés pour `template` : `template titre(texte: text, taille: number in 40..200)` | Une IA qui appelle le modèle avec une taille de 900 est arrêtée à la compilation, avec la ligne |
| **Spécification rangée à part** | Les promesses dans `film.garanties.mdsl`, que `project_write` refuse de modifier sans l'accord de la personne | « L'IA corrige l'image, jamais la règle » devient une règle du programme, pas une consigne |
| **Contrats du code étranger (`.axioms`)** | Un composant `.tsx` ou `.wgsl` déclare ce qu'il accepte : `extern ./titre.tsx { texte: text, de: seconds }` | Une prop mal écrite (`txte`) ou d'un mauvais type est signalée avant le rendu, et l'atelier sait ce que chaque composant attend |
| **Pas de NaN caché** | Un calcul qui donne l'infini ou « pas un nombre » est une erreur, pas seulement la division par zéro | Plus de position invisible parce qu'un calcul a mal tourné |
| **Des règles d'inférence simples et prévisibles** | Aucune valeur par défaut cachée : `mde-lang explain film.mdsl` montre ce que chaque `default` a ajouté | L'IA et la personne voient d'où vient chaque réglage |

### Ce que Rust apporte d'autre

| Idée de Rust | Dans MDE | Ce que ça donne |
| --- | --- | --- |
| **`match`** | `match $style { neon => { … }, papier => { … }, _ => { … } }` | Un même modèle pour plusieurs styles, sans `if` imbriqués |
| **Mise à jour d'une structure** (`..base`) | `{ ..$camera, position 0 2 8 }` | On reprend un réglage en ne changeant qu'une ligne : moins de copies |
| **Avertissements « inutilisé »** | Un `let`, un `template` ou un `asset` jamais lu est signalé | Les films restent propres ; une faute de nom se voit |
| **`fn` calculée à la compilation** (`const fn`) | `fn arc(i) = ($i * 30deg)` | Les petites formules répétées sont écrites une fois |
| **`rustfmt`** | `mde-lang fmt` : le décompilateur écrit déjà une forme canonique | Tous les films se ressemblent, les différences de Git sont lisibles |
| **`rustc --explain`** | `mde-lang explain doublon` : la règle, un exemple faux et un exemple juste | Une petite IA comprend l'erreur sans lire tout le guide |
| **`///` et `rustdoc`** | Un commentaire `///` au-dessus d'un `template` est servi par le MCP comme sa fiche | Les modèles de l'atelier se documentent tout seuls |
| **`#[test]`** | `test "le titre est lisible" at 2s { … }`, relié à `garantit` | Une vérification nommée, relancée à chaque rendu |
| **Modules avec `pub`** | `import ./commun.mdsl { titre, accent }` : on choisit ce qu'on importe | Pas de nom qui arrive par surprise |
| **Itérateurs** | `for (i, mot) in enumerate([Bonjour, monde])` | Le numéro et la valeur ensemble, sans calcul |

### Fait dès maintenant, parce que c'est petit et sûr

Deux avertissements, pensés pour les petites IA, et testés :

- `mots-sans-guillemets` : `texte Bonjour le monde` donne une liste de trois mots. L'avertissement propose `texte "Bonjour le monde"` ou, pour une vraie liste, `texte [Bonjour, le, monde]`. Le décompilateur écrit désormais une liste de mots entre crochets.
- `mot-du-langage` : `objet sphere { … }` au lieu de `object` devient une simple clé. L'avertissement donne le mot anglais.

### Fait le 29 décembre, pensé pour les IA

Les quatre points de l'ordre ci-dessous, à la demande de la personne :

| Point | Comment l'écrire | Ce que voit l'IA |
| --- | --- | --- |
| Paramètres typés | `template carte(titre: text, duree: time 1s..8s = 3s, ton: neon\|papier = neon)` | `type` : « un nombre entre 40 et 200 attendu, reçu 900 », et la signature du modèle |
| Composants décrits | `extern ./titre.tsx { texte: text, couleur: color = #ffffff }` | `prop-inconnue` avec le nom proche, `prop-manquante`, `type`, à la ligne du `layer` |
| Noms inutilisés | rien à écrire ; `_nom` pour en garder un | `inutilise`, un avertissement |
| Explications | `mde-lang explain type` | la règle et un exemple juste, envoyés aussi par `project_write` sous `rules` |
| Réglages repris | `vue { ..$camera, position 0 2 8 }` | les clés écrites l'emportent, sans `doublon` |
| `match` | `match $style { neon { … } _ { … } }`, ou `couleur match $style { neon #0ff, _ #fff }` | `match-sans-cas` liste les cas |
| Promesses à part | `film.promises.mdsl` : `promise "Moins d'une minute" { max-duration 60s }` | `promesse-non-tenue` à la ligne de la promesse ; `project_write` refuse le fichier |

Restent des idées : `fn` calculées, `mde-lang fmt`, `///` servi comme fiche, `test` relié à `garantit`, `import { noms }`, `enumerate`.

### L'ordre proposé

1. **Paramètres typés et `extern`** pour les composants : ce sont les fautes les plus fréquentes des IA.
2. **Avertissements « inutilisé »** et **`mde-lang explain`** : petits, utiles tout de suite.
3. **`..base`** et **`match`** : moins de texte répété.
4. **Le fichier des promesses à part**, avec l'étape 7 (`garantit`) de [mde-langage.md](mde-langage.md).

Chaque point se mesure comme le reste : moins de caractères écrits, moins d'erreurs au premier essai sur le banc des IA.

## 3. Un rendu en Rust : une amélioration artistique ?

### Où on en est

- **La 3D est déjà en Rust** : `crates/ms-scene`, avec `wgpu`. Mesuré le 28 décembre sur le petit PC (i5-7300U, HD 620) : de 33 à 50 ms par image en 1080p, contre 104 à 387 ms avant ([moteur-3d.md](moteur-3d.md)).
- **La 2D passe par Chrome** : chaque calque `.tsx` (React, GSAP, WebGL 2) est dessiné dans une page, converti en NV12 par la carte graphique et envoyé à FFmpeg. Mesuré : il faut compter 90 ms de plus pour chaque image où un titre bouge.
- **Le flou de mouvement** redessine l'image jusqu'à dix fois.

### Ce qu'un rendu 2D en Rust gagnerait, pour l'image

| Gain | Pourquoi | Ce qu'on verrait |
| --- | --- | --- |
| **Couleurs en 16 bits, en lumière linéaire** | NV12 est en 8 bits et 4:2:0 ; un rendu à soi peut mélanger en 16 bits et sortir en 10 bits | Des dégradés sans bandes, des lueurs et des fondus plus doux |
| **Flou de mouvement juste et peu cher** | Le moteur connaît la vitesse de chaque élément : il floute selon elle au lieu de tout redessiner | Un vrai flou sur les titres, possible sur toutes les images |
| **Un seul monde pour la 2D et la 3D** | Un titre peut recevoir les ombres, la lumière et le flou de la scène 3D | Un texte posé dans un décor, plus de calque collé dessus |
| **Plus d'échantillons pour le même temps** | Le temps gagné (estimation : plusieurs fois plus rapide que la page) sert à la qualité | Bords plus nets, grain de film, effets de lumière plus fins |
| **Aperçu égal au rendu** | Le même code dessine la fenêtre et la vidéo | Ce qu'on règle dans la fenêtre est ce qui sort |

### Ce que ça coûterait

- **La liberté du niveau 4.** Les IA écrivent très bien React, CSS et GSAP. Les composants `.tsx` de l'atelier et des films existants doivent continuer de marcher.
- **La typographie.** Chrome met en page le texte de toutes les langues, avec césure, ligatures et polices variables. En Rust, il faut assembler des bibliothèques de mise en page de texte (`parley` ou `cosmic-text`) et de dessin vectoriel (`vello`, `resvg` pour le SVG) : un gros travail, à comparer image par image.
- **Le temps.** Estimation : plusieurs semaines pour les calques simples (texte, formes, images, fondus), bien plus pour approcher tout ce que fait une page web.
- **Le risque de régression.** La règle de `CLAUDE.md` s'applique : aucune accélération ne coûte de qualité, et les images sont comparées côte à côte avant de garder quoi que ce soit.

### Conclusion

**Oui, c'est envisageable, mais pas comme un remplacement d'un coup.** La voie qui gagne en beauté sans rien perdre :

1. **Composer en Rust** : les calques sortis de Chrome et les scènes 3D sont mélangés par la carte graphique en 16 bits, avec un flou selon la vitesse. Chrome reste pour dessiner les `.tsx`. Gain attendu : dégradés et flou.
2. **Les calques du catalogue en Rust** : texte, formes, images, fondus, déjà décrits dans `film.json`, sans page. Les `.tsx` restent dans Chrome, comme une porte de sortie.
3. **Le texte en volume** (étape 5 de [mde-langage.md](mde-langage.md)) dans le moteur 3D, pour que les titres vivent dans les décors.

Chaque étape se juge sur le même extrait de 10 secondes et le film d'entraînement 5, avec les images côte à côte. Aucun chiffre de cette partie n'est mesuré, sauf ceux marqués comme tels.

## 4. Artistique : l'améliorer, et le passer en Rust ?

« Artisque », dans la demande de la personne, est le SDK `@motion-studio/artistique` (`packages/artistique`). Le mot exact « artisque » n'apparaît nulle part dans le dépôt, et aucun dépôt de `inovachrist-eng` ne porte ce nom ni « artistique » (recherche GitHub du 29 décembre).

### Ce qu'il est aujourd'hui

56 fichiers TypeScript, environ 19 900 lignes (comptées le 29 décembre), 145 tests qui passent. Le serveur MCP et `scripts/render-artistique.mjs` l'utilisent. Il fait cinq métiers différents :

| Métier | Fichiers principaux | Lignes (environ) |
| --- | --- | --- |
| **Lire et compléter le film** : versions anciennes, valeurs par défaut, jetons de style | `resolver.ts`, `ir.ts`, `migrator.ts`, `mde-v6.ts`, `tokens-resolver.ts` | 1 300 |
| **Vérifier le film** | `validate.ts`, `validator-v7.ts`, `contracts.ts`, `contract-engine.ts`, `diagnostics.ts`, `contrast-guard.ts` | 2 400 |
| **Calculer le mouvement** : courbes, physique, contraintes, caméra | `timeline.ts`, `physics.ts`, `kinematics-2d.ts`, `constraints.ts`, `camera.ts` | 1 200 |
| **Écrire la page que Chrome dessine** : HTML, React, GSAP, Tailwind, code coloré | `compiler.ts`, `scene-page.ts`, `scene-react.ts`, `scene-use.ts`, `backgrounds.ts`, `shiki.ts` | 2 100 |
| **Aider l'IA à créer** : pilote automatique, plans, modèles, styles, diagrammes, personnages | `autopilot.ts`, `planner.ts`, `archetypes.ts`, `templates.ts`, `style-packs.ts`, `vector-story.ts`, `diagrams.ts`… | 3 500 |

Et `spatial-world-3d.ts` (1 270 lignes) dessine un monde 3D en WebGL écrit à la main, alors que le moteur Rust `ms-scene` fait aujourd'hui ce travail.

### Ce qui ne va pas

- **Le même format est vérifié à cinq endroits** : `validate.ts` et `validator-v7.ts` dans Artistique, `packages/mde-core` (TypeScript), `crates/ms-mde-core` (Rust) et maintenant `crates/ms-mde-lang`. Une règle ajoutée à l'un manque aux autres, et l'IA peut recevoir deux réponses différentes pour le même film.
- **Les erreurs parlent de `film.json`, pas de `film.mdsl`** : « scène kerma, calque 3 ». Le langage sait pourtant quelle ligne a écrit chaque élément (`mde-lang compile --map`), mais Artistique ne s'en sert pas.
- **Des noms de version dans les fichiers** (`validator-v7`, `mde-v6`, `autopilot-v54`) : on ne sait plus quelle partie est la règle d'aujourd'hui.
- **Tout est exporté en bloc** (`index.ts`) : impossible de voir par les imports ce qui sert encore.

### L'améliorer, même sans Rust

1. **Les erreurs à la ligne du `.mdsl`** : quand le film vient de `film.mdsl`, chaque problème trouvé par Artistique est rapporté à la ligne qui l'a écrit, grâce à la carte du langage. C'est le plus utile pour l'IA, et c'est petit.
2. **Un seul vérificateur** : garder une seule liste de règles, et faire des autres des appels à celle-là.
3. **Retirer `spatial-world-3d.ts`** au profit de `scene-3d`, après avoir comparé les images des films qui l'utilisent.
4. **Des noms sans version**, et des imports directs plutôt que le bloc `index.ts`.

### Le passer en Rust ?

**En partie, oui. En entier, non.**

| Partie | En Rust ? | Pourquoi |
| --- | --- | --- |
| Lire et compléter le film | **Oui** | C'est le travail du langage (`ms-mde-lang`). La fenêtre Rust pourrait préparer un film sans Node |
| Vérifier le film | **Oui, en premier** | Une seule vérification, dans le même crate que le langage : chaque erreur arrive avec sa ligne `.mdsl`, sa règle (`mde-lang explain`) et le même texte partout. `packages/mde-native` sait déjà appeler un programme Rust, avec un repli TypeScript |
| Calculer le mouvement | **Oui, ensuite** | Des calculs purs, rapides en Rust, qui préparent les formules de l'étape 2 de [mde-langage.md](mde-langage.md) et peuvent nourrir `ms-scene` |
| Écrire la page de Chrome | **Non** | React, GSAP, Tailwind et Shiki vivent en JavaScript ; les composants `.tsx` restent la porte de sortie du niveau 4 |
| Aider l'IA à créer | **Pas maintenant** | Ce sont des choix d'auteur qui changent souvent ; TypeScript va plus vite pour les essayer |

**Ce que ça ne changera pas** : la vitesse d'une vidéo. Artistique prépare chaque scène une fois ; le temps est passé à dessiner chaque image dans Chrome (mesuré : 90 ms de plus par image où un titre bouge) et dans le moteur 3D. Gagner du temps de rendu, c'est la partie 3, pas Artistique. Estimation : le passage en Rust des trois premières parties gagne en sûreté et en clarté, pas en minutes de rendu.

### Les étapes proposées

1. **Les erreurs d'Artistique à la ligne du `.mdsl`** (petit, sans Rust).
2. **Une seule vérification en Rust** : porter les règles de `validate.ts` et `validator-v7.ts` dans le crate du langage, les appeler depuis TypeScript, et garder l'ancien code jusqu'à ce que les 16 films du dépôt et le banc donnent exactement les mêmes problèmes. Estimation : quelques jours.
3. **La lecture et le mouvement en Rust**, avec des types TypeScript générés depuis Rust, comme ceux de l'ancien portail. Estimation : une à deux semaines.
4. **Garder en TypeScript** la page de Chrome et l'aide à la création ; retirer `spatial-world-3d.ts` quand `scene-3d` le remplace sur les mêmes images.

Chaque étape se juge sur les films du dépôt : mêmes problèmes trouvés, mêmes images, rien de perdu.

**Commencé le 29 décembre** : l'étape 1 et la partie `validate.ts` de l'étape 2 sont faites (25 règles sur 27, comparées au TypeScript sur 11 films). La suite est tenue dans [artistique-rust.md](artistique-rust.md).
