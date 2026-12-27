<h1 align="center">Comment marche Motion Design Everything</h1>

<p align="center">
  Tu décris une vidéo. Ton ordinateur la dessine, image par image, et te rend un MP4.<br>
  Ce guide montre comment, sans rien connaître au code.
</p>

<p align="center">
  <img src="guide-visuel/effet-foule.webp" width="49%" alt="Quelques pains en gros plan, puis la caméra recule : ils sont 1 240">
  <img src="guide-visuel/effet-rue.webp" width="49%" alt="Une rue la nuit : sept boutiques s'allument l'une après l'autre">
</p>

<p align="center"><sub>Ces deux animations sortent du moteur de MDE. Tout y est calculé : aucune vidéo n'a été filmée.</sub></p>

<table align="center">
  <tr>
    <td><b>Comprendre</b><br><a href="#1-la-vue-densemble">1. La vue d'ensemble</a><br><a href="#2-les-sept-parties-et-leur-effet">2. Les sept parties et leur effet</a><br><a href="#3-sous-le-capot--rust-nodejs-et-le-sdk">3. Rust, Node.js et le SDK</a></td>
    <td><b>Voir</b><br><a href="#4-comment-une-image-se-met-à-bouger">4. Comment une image bouge</a><br><a href="#5-les-effets-visuels">5. Les effets visuels</a><br><a href="#6-la-3d-et-la-caméra">6. La 3D et la caméra</a></td>
    <td><b>Suivre</b><br><a href="#7-le-chemin-de-la-donnée-jusquau-film">7. Le chemin de la donnée</a><br><a href="#8-essayer">8. Essayer</a></td>
  </tr>
</table>

## 1. La vue d'ensemble

<p align="center"><img src="guide-visuel/vue-ensemble.svg" width="100%" alt="Toi, l'IA et le portail parlent au programme, qui utilise l'atelier et les moteurs pour fabriquer le MP4"></p>

Imagine un studio de cinéma :

| Dans un studio | Dans MDE |
| --- | --- |
| Le client, qui a l'idée | **Toi** |
| Le réalisateur, qui écrit les scènes | **L'IA**, par exemple Claude Code |
| Le téléphone entre le réalisateur et le studio | **Le MCP**, la liste d'outils que l'IA peut utiliser |
| L'école où le réalisateur a appris son métier | **Les skills** |
| Le chef de plateau, qui organise tout | **Le programme** |
| Les décors et accessoires déjà prêts | **L'atelier** |
| Les caméras et la table de montage | **Les moteurs** |
| La salle où tu regardes le résultat | **Le portail** |

> [!NOTE]
> Le film est dessiné et rangé **chez toi**. Deux choses passent par Internet : l'IA, qui répond en ligne, et la voix de synthèse Edge, si tu la choisis. Son texte est alors envoyé à Microsoft.

## 2. Les sept parties et leur effet

### Le portail : ta fenêtre sur le studio

C'est une page ouverte dans ton navigateur. Tu y vois tes films, les rendus en cours, les voix et l'atelier.

**Son effet :** tu suis le travail de l'IA sans lire une ligne de code.

### Le MCP : les mains de l'IA

Une IA seule ne sait que parler. Le MCP lui donne des outils : créer un projet, écrire une scène, regarder une image, lancer le rendu.

<table>
  <tr><th>L'IA appelle</th><th>Ce qui se passe</th></tr>
  <tr><td><code>project_create</code></td><td>Le dossier du film est créé, avec un guide court et des effets proches du sujet</td></tr>
  <tr><td><code>atelier_use</code></td><td>Les effets choisis sont copiés dans le film</td></tr>
  <tr><td><code>project_write</code></td><td>Les scènes sont écrites, puis contrôlées</td></tr>
  <tr><td><code>project_preview</code></td><td>L'IA <b>voit</b> son film à plusieurs instants, et corrige</td></tr>
  <tr><td><code>project_render</code></td><td>Le film part dans la file des rendus</td></tr>
  <tr><td><code>atelier_save</code></td><td>Ce qui a marché est gardé pour le prochain film</td></tr>
</table>

**Son effet :** une IA peut travailler sans connaître le code de MDE.

### Les skills : le savoir-faire de l'IA

Le MCP donne des **mains** à l'IA. Un **skill** lui donne le **métier** : un guide écrit, que l'IA lit avant de travailler. Celui des films s'appelle `mde`.

<p align="center"><img src="guide-visuel/skills.svg" width="100%" alt="Une demande courte passe par le guide mde, qui n'ouvre que la page utile"></p>

L'IA le reçoit **au bon moment**, même si elle n'a pas accès au code :

| Quand | Ce que le MCP lui donne |
| --- | --- |
| **Le projet est créé** | La méthode, tes goûts et la liste des pages utiles |
| **Elle regarde son film** | Cinq questions, celles d'un directeur artistique exigeant |
| **Le film est fini** | La façon de te le présenter |

Pour un point précis, comme la caméra ou le récit, elle demande la page avec `get_skill`.

| L'avantage | Ce que ça change |
| --- | --- |
| **Peu de mots suffisent** | L'IA choisit seule la direction, l'histoire et le rythme, puis te dit ses choix |
| **Elle se critique** | Elle regarde les vraies images, trouve le point faible et le corrige avant de te montrer |
| **Elle reste honnête** | Aucun chiffre inventé, et chaque photo garde sa licence et son auteur |
| **Elle dépense moins** | Pour un film court, le guide et une page suffisent : environ un quart du texte total |
| **Tes goûts sont respectés** | Elle lit d'abord `VISION.md`, où sont notés tes choix |
| **On l'améliore sans coder** | Un skill est du texte : une leçon ajoutée sert à tous les films suivants |

<details>
<summary><b>Les autres skills du projet</b></summary>

<br>

| Skill | À quoi il sert |
| --- | --- |
| `media-use` | Trouver ou préparer sons, images, voix et sous-titres |
| `impeccable` | Dessiner et critiquer une page web |
| `project-analysis` | Étudier un site existant : couleurs, style, composants |
| `component-intelligence` | Repérer deux composants trop semblables |
| `performance-optimization` | Mesurer avant et après une optimisation |
| `token-efficiency` | Faire lire moins de texte à l'IA |
| `documentation-maintenance` | Garder la documentation d'accord avec le code |
| `artistique-sdk` | Entretenir l'ancien format de scènes |

</details>

**Son effet :** l'IA travaille comme un métier s'apprend : elle comprend, choisit, regarde et corrige.

### Le programme : le chef de plateau

Il reçoit les demandes de l'IA et du portail. Il les met dans une seule file, pour ne pas étouffer ton ordinateur.

<p align="center"><img src="guide-visuel/file-des-rendus.svg" width="100%" alt="Un film demandé attend, est dessiné, puis il est fini ou échoué avec la raison"></p>

**Son effet :** tu peux demander plusieurs films d'un coup. Sur un petit PC, ils passent un par un.

### Le film : une pile de calques

Un film est un fichier, `film.json`, qui liste des **scènes**. Une scène empile des **calques**, comme des feuilles transparentes.

<p align="center"><img src="guide-visuel/calques.svg" width="100%" alt="Un fond, un objet et un texte se superposent pour donner l'image finale"></p>

**Son effet :** on change un calque sans toucher aux autres.

### L'atelier : la mémoire

Chaque effet réussi y est rangé avec sa fiche et ses réglages. Les effets sont reliés entre eux : en trouver un mène à ceux qui vont avec.

<p align="center"><img src="guide-visuel/atelier.svg" width="100%" alt="Réseau d'effets reliés ; Rythme et Dessin servent à beaucoup d'autres"></p>

Ce qui sert souvent reste en tête. Ce qui ne sert plus s'efface peu à peu des recherches, sans être supprimé.

**Son effet :** le prochain film part de ce qui marche déjà, au lieu de repartir de zéro.

### Les moteurs : les caméras et le montage

Un navigateur invisible dessine chaque image. Un outil appelé **FFmpeg** les colle à la suite et ajoute le son.

Chaque scène finie est gardée en réserve :

<p align="center"><img src="guide-visuel/cache.svg" width="100%" alt="Quand la scène 3 change, elle seule est redessinée"></p>

**Son effet :** une petite correction ne fait pas tout recommencer.

## 3. Sous le capot : Rust, Node.js et le SDK

MDE est fait de deux mondes, chacun pour ce qu'il fait le mieux. **Rust** organise, **Node.js** dessine.

<p align="center"><img src="guide-visuel/rust-et-node.svg" width="100%" alt="Rust demande un rendu à Node.js, qui répond avec l'avancement ; chacun a ses bibliothèques"></p>

### Rust : le chef de plateau

Rust est un langage qui donne des programmes rapides et légers. C'est lui, le fichier `MotionStudio.exe`.

| L'avantage | Ce que ça change pour toi |
| --- | --- |
| **Léger** | Il occupe environ 23 Mo de mémoire au repos : il peut rester ouvert toute la journée |
| **Un seul fichier** | Le portail est rangé dedans : pas de serveur web à installer |
| **Solide** | Rust repère beaucoup d'erreurs avant même que le programme démarre |
| **Il fait plusieurs choses à la fois** | Le portail répond pendant qu'un film se dessine |
| **Il tient ses équipes** | Tu arrêtes un rendu : il ferme aussi le navigateur et FFmpeg, rien ne traîne |
| **Il se souvient** | La file est enregistrée : elle survit à un redémarrage |

<details>
<summary><b>Les bibliothèques Rust, une par une</b></summary>

<br>

| Bibliothèque | Son rôle dans MDE |
| --- | --- |
| `axum` | Répond au portail et aux outils de l'IA, sur ton ordinateur seulement |
| `tokio` | Mène plusieurs tâches en même temps |
| `sqlx` et SQLite | Gardent la file, les rendus et les réglages |
| `rust-embed` | Range le portail à l'intérieur du programme |
| `sysinfo` | Mesure le processeur et la mémoire |
| `tray-icon` | Affiche l'icône près de l'horloge |
| `sha2` | Donne à un fichier une empreinte, pour savoir s'il a changé |
| `ts-rs` | Écrit pour le portail la forme exacte des données, pour que les deux restent d'accord |

</details>

### Node.js : l'équipe de tournage

Node.js fait tourner du JavaScript hors du navigateur. MDE l'a choisi pour une raison simple : **le web a déjà d'excellents outils de texte et d'animation**.

Rust le démarre pour un rendu et l'arrête à la fin. Entre deux films, le moteur ne prend donc aucune mémoire.

<table>
  <tr><th>Étape</th><th>Bibliothèque</th><th>Ce qu'elle fait</th></tr>
  <tr><td rowspan="2"><b>Vérifier</b></td><td><code>zod</code></td><td>Refuse une demande mal remplie, et dit pourquoi</td></tr>
  <tr><td><code>esbuild</code></td><td>Prépare en un instant les effets écrits en React</td></tr>
  <tr><td rowspan="4"><b>Dessiner</b></td><td><code>react</code></td><td>Construit chaque effet comme une pièce à réglages</td></tr>
  <tr><td><code>tailwindcss</code></td><td>Donne les couleurs, les tailles et les espaces</td></tr>
  <tr><td><code>lucide</code>, <code>simple-icons</code></td><td>Fournissent les icônes et les logos</td></tr>
  <tr><td><code>shiki</code></td><td>Colorie le code informatique montré à l'écran</td></tr>
  <tr><td><b>Animer</b></td><td><code>gsap</code></td><td>Règle les entrées et les sorties dans les mises en page toutes prêtes</td></tr>
  <tr><td><b>Parler</b></td><td><code>msedge-tts</code></td><td>Lit le texte à voix haute et donne la seconde de chaque mot</td></tr>
  <tr><td><b>Filmer</b></td><td><code>playwright-core</code></td><td>Pilote un navigateur invisible, dans le moteur des longs documentaires</td></tr>
  <tr><td><b>Écouter l'IA</b></td><td><code>@modelcontextprotocol/sdk</code></td><td>Présente les outils MCP à l'IA</td></tr>
</table>

FFmpeg n'est pas une bibliothèque : c'est un programme à part, que Node.js appelle pour monter la vidéo.

### Le SDK Artistique : le traducteur

Un **SDK** est une boîte à outils pour fabriquer quelque chose. Celui de MDE s'appelle **Artistique**. Il transforme quelques lignes en une image animée.

<p align="center"><img src="guide-visuel/sdk.svg" width="100%" alt="Le SDK reçoit une description courte, la contrôle, en fait une page web, et cette page donne l'image de n'importe quel instant"></p>

L'IA dit **quoi** montrer. Le SDK s'occupe du **comment**. Il accepte deux façons de travailler :

| Façon | Ce que c'est | Pour quoi |
| --- | --- | --- |
| **Les mises en page prêtes** | 29 modèles en 6 familles : édition, cinéma, données, code, 3D, capture de site | Aller vite |
| **Les effets de l'atelier** | Des pièces à réglages, à combiner, avec tes propres dessins | Un film qui ne ressemble qu'à lui |

**Sa force : économiser la mémoire.** Il ne garde jamais tout le film ouvert.

<p align="center"><img src="guide-visuel/memoire.svg" width="100%" alt="MDE garde une seule scène en mémoire et range les scènes finies sur le disque"></p>

Une scène est dessinée, rangée sur le disque, puis oubliée. Sur quatre films d'essai, un rendu complet a pris entre 600 et 735 Mo au plus fort, navigateur compris, sur un PC de 8 Go. Un ordinateur plus puissant dessine plusieurs scènes à la fois, pour aller plus vite.

**Son effet :** l'IA écrit moins, se trompe moins, et un petit ordinateur suffit.

## 4. Comment une image se met à bouger

<p align="center"><img src="guide-visuel/image-par-image.svg" width="100%" alt="Un pain qui arrive par le haut, à cinq instants"></p>

C'est le principe du dessin animé. À 30 images par seconde, l'œil voit un mouvement continu.

MDE n'enregistre pas l'écran : il **calcule** l'image de chaque instant. Un ordinateur lent met plus de temps, mais il produit la même fluidité.

Ensuite, tout est dans la façon de bouger :

<p align="center"><img src="guide-visuel/mouvements.svg" width="100%" alt="Quatre courbes : arrive, voyage, ressort, souffle, chacune suivie par une bille"></p>

| Mouvement | L'effet sur le spectateur | Pour quoi |
| --- | --- | --- |
| `arrive` | Net, décidé | Un titre, un chiffre qui entre |
| `voyage` | Calme, naturel | La caméra, un objet qui se déplace |
| `ressort` | Vivant, joyeux | Un objet qui se pose |
| `souffle` | Présent, jamais figé | Un décor, une lumière |

## 5. Les effets visuels

Voici huit effets de l'atelier, dessinés par MDE pour une boulangerie imaginaire.

<table>
  <tr>
    <td width="50%"><img src="guide-visuel/effet-foule.webp" width="100%" alt="La caméra recule sur 1 240 pains"><br><b>Foule comptée</b><br>Un objet, puis des centaines, au nombre exact.<br><i>Fait ressentir une grande quantité.</i></td>
    <td width="50%"><img src="guide-visuel/effet-part.webp" width="100%" alt="92 pains sur 100 s'allument"><br><b>Part allumée</b><br>Une vague en allume 92 sur 100.<br><i>Remplace un camembert, et se retient mieux.</i></td>
  </tr>
  <tr>
    <td><img src="guide-visuel/effet-rue.webp" width="100%" alt="Les rideaux de sept boutiques se lèvent"><br><b>Rue qui s'ouvre</b><br>Les rideaux se lèvent un à un.<br><i>Compte des lieux et donne une ambiance.</i></td>
    <td><img src="guide-visuel/effet-jours.webp" width="100%" alt="Le soleil se lève trois fois"><br><b>Jours qui passent</b><br>Le soleil se lève et se couche.<br><i>Fait sentir l'attente.</i></td>
  </tr>
  <tr>
    <td><img src="guide-visuel/effet-points.webp" width="100%" alt="Des points se séparent en deux groupes"><br><b>Matière de points</b><br>Des grains se séparent en groupes.<br><i>Compare deux masses d'un coup d'œil.</i></td>
    <td><img src="guide-visuel/effet-mots.webp" width="100%" alt="La phrase Le pain respire naît mot par mot"><br><b>Mots portés par la voix</b><br>Chaque mot naît quand la voix le dit.<br><i>Dirige l'attention sur un seul mot.</i></td>
  </tr>
  <tr>
    <td><img src="guide-visuel/effet-profondeur.webp" width="100%" alt="La caméra avance vers la rue, le texte grossit plus vite"><br><b>Plans en profondeur</b><br>Le proche bouge plus vite que le lointain.<br><i>Donne du relief à une image plate.</i></td>
    <td><img src="guide-visuel/effet-orbite.webp" width="100%" alt="Trois cartes tournent autour d'un centre"><br><b>Cartes en orbite</b><br>Celle dont on parle vient devant.<br><i>Présente plusieurs choses sans les aligner.</i></td>
  </tr>
</table>

Le **grand chiffre** des quatre premiers est un neuvième effet, posé par-dessus. Les effets se combinent.

### Passer d'une scène à l'autre

<table>
  <tr>
    <td width="20%"><img src="guide-visuel/passage-cut.webp" width="100%" alt="Coupe nette"><br><b>cut</b><br><i>Net, rapide</i></td>
    <td width="20%"><img src="guide-visuel/passage-dissolve.webp" width="100%" alt="Fondu"><br><b>dissolve</b><br><i>Doux, le temps passe</i></td>
    <td width="20%"><img src="guide-visuel/passage-fadeblack.webp" width="100%" alt="Passage par le noir"><br><b>fadeblack</b><br><i>Une page se tourne</i></td>
    <td width="20%"><img src="guide-visuel/passage-circleopen.webp" width="100%" alt="Ouverture en cercle"><br><b>circleopen</b><br><i>Une révélation</i></td>
    <td width="20%"><img src="guide-visuel/passage-zoomin.webp" width="100%" alt="Zoom avant"><br><b>zoomin</b><br><i>On entre dans le sujet</i></td>
  </tr>
</table>

### Le son

| Élément | Son effet |
| --- | --- |
| La voix | Elle commande : les mots et les objets arrivent quand elle les dit |
| La musique | Elle donne l'humeur, et baisse quand la voix parle |
| Les petits sons | Ils donnent du poids à un geste : un choc, un souffle, une note |

## 6. La 3D et la caméra

<p align="center"><img src="guide-visuel/monde-3d.webp" width="100%" alt="La caméra avance vers une arche, tourne, passe près d'une tour puis arrive devant un grand anneau"></p>

<p align="center"><sub>Un monde en 3D dessiné par MDE. La caméra vole dedans, sans aucune coupe.</sub></p>

### Comment la profondeur tient sur un écran plat

<p align="center"><img src="guide-visuel/perspective.svg" width="100%" alt="Deux pains de même taille : le plus proche occupe plus de place sur l'écran que le plus lointain"></p>

C'est la **perspective**. MDE refait ce calcul pour chaque point et pour chaque image. Il ajoute ensuite la lumière et le brouillard, qui efface doucement ce qui est loin.

### Quatre façons de faire du relief

| Niveau | Ce que c'est | Où le trouver | Quand l'utiliser |
| --- | --- | --- | --- |
| **1. Les plans** | Des images plates, placées plus ou moins loin | `plans-en-profondeur` | Donner vie à une photo |
| **2. Les cartes** | Des cartes plates qui tournent dans l'espace | `cartes-en-orbite` | Présenter plusieurs choses |
| **3. Les objets** | 16 petits objets en volume, construits pièce par pièce | Le moteur des longs documentaires | Montrer une idée : une maison, de l'argent, un vote |
| **4. Le monde** | Un vrai espace, avec un sol, un ciel et 10 familles de formes | `spatial-world` | Voyager d'une idée à l'autre sans coupure |

Six des objets du niveau 3 :

<p align="center"><img src="guide-visuel/objets-3d.webp" width="80%" alt="Une maison, une usine, des pièces, des personnes, une balance et des marches se construisent en volume"></p>

> [!TIP]
> Plus de 3D ne veut pas dire plus beau. Le guide de MDE conseille d'abord une vraie photo découpée en plans. La vraie 3D sert quand le **volume** ou le **voyage** apporte quelque chose.

### La caméra

Il n'y a pas de vraie caméra : c'est un point de vue calculé. Elle peut donc aller partout.

<p align="center"><img src="guide-visuel/gestes-camera.svg" width="100%" alt="Six gestes : avancer, zoomer, glisser, tourner autour, pencher, faire le point"></p>

**Avancer** et **zoomer** se ressemblent, mais regarde le pain. Quand la caméra avance, il grossit plus vite que la montagne : on se déplace. Quand elle zoome, tout grossit pareil : on reste sur place.

### Diriger la caméra dans un monde 3D

On ne la pilote pas image par image. On pose quelques **points de passage**, et MDE trace une courbe douce entre eux.

<p align="center"><img src="guide-visuel/vol-camera.svg" width="100%" alt="Vue du ciel du monde 3D : la caméra suit une courbe par quatre points, avec l'image vue à chacun"></p>

Un point de passage s'écrit en une ligne :

```json
{ "atSec": 2.6, "eye": [-520, 340, 560], "target": [0, 230, -300], "fovDeg": 48, "rollDeg": -2 }
```

| Réglage | En clair | Son effet |
| --- | --- | --- |
| `atSec` | À quelle seconde | Le rythme du voyage |
| `eye` | Où est la caméra | De près : intime. De haut : on comprend l'ensemble |
| `target` | Ce qu'elle regarde | Le sujet de l'image |
| `fovDeg` | La largeur de vue | Large : vertige et espace. Étroite : tout se resserre |
| `rollDeg` | L'inclinaison | Un peu de vitesse ou de tension |
| `focusDist` | La distance nette | Les photos placées ailleurs deviennent floues |

<details>
<summary><b>La caméra dans chaque sorte de film</b></summary>

<br>

| Sorte de film | Ce que fait la caméra |
| --- | --- |
| **Effets de l'atelier** | Elle fait partie de l'effet : `avance` et `derive` dans `plans-en-profondeur`, le recul dans `foule-comptee` |
| **Mises en page prêtes** | Elle entre dans la scène : de côté, d'en haut, d'en bas, en avant ou en arrière |
| **Longs documentaires** | Elle voyage toute seule d'une idée à la suivante et cadre le sujet |
| **Monde 3D** | Elle suit tes points de passage |

</details>

**Leur effet :** le spectateur ne regarde plus une suite de diapositives. Il a l'impression d'être quelque part.

## 7. Le chemin de la donnée jusqu'au film

Suivons un seul nombre, **1 240 pains par jour**. La bille orange suit son trajet.

<p align="center"><img src="guide-visuel/chemin-de-la-donnee.svg" width="100%" alt="Le nombre 1240 est écrit dans un fichier, désigné par la scène, contrôlé, donné à l'effet, dessiné image par image, assemblé avec le son, puis rangé dans le film"></p>

| Étape | Ce qui entre | Ce qui sort | Pourquoi |
| --- | --- | --- | --- |
| **1. Écrire** | Ton chiffre | Un fichier de données | Il n'existe qu'à un seul endroit |
| **2. Désigner** | Le nom du chiffre | Une scène | Personne ne le recopie, donc pas de faute de frappe |
| **3. Contrôler** | La scène | Un accord, ou une erreur claire | Une erreur se voit avant d'avoir attendu le rendu |
| **4. Calculer** | 1240 | La place de 1 240 pains | Le dessin dit exactement le chiffre |
| **5. Dessiner** | L'instant `t` | Une image fixe | La même demande donne toujours la même image |
| **6. Assembler** | Les images et le son | Une vidéo par scène, puis le film | Les scènes inchangées sont réutilisées |
| **7. Ranger** | Le film fini | `sorties/v01.mp4` | Un film raté ou coupé n'arrive jamais ici |

<details>
<summary><b>Et si quelque chose se passe mal ?</b></summary>

<br>

| Problème | Ce que fait MDE |
| --- | --- |
| Le nom du chiffre est mal écrit | Il s'arrête à l'étape 3 et dit lequel |
| Une scène ne se dessine pas | Il arrête le rendu et donne la scène et la seconde |
| Le programme est fermé en plein rendu | Le film reprend sa place dans la file au prochain lancement |
| Tu refais un rendu | L'ancien film reste, le nouveau s'appelle `v02` |

</details>

<details>
<summary><b>Où sont rangés les fichiers d'un film ?</b></summary>

<br>

```text
mon-film/
├── VISION.md      l'idée, en quelques lignes
├── film.json      les scènes
├── donnees/       les chiffres
├── medias/        les photos et les vidéos
├── voix/          la voix enregistrée
└── sorties/       les films finis
```

</details>

## 8. Essayer

Pour lancer MDE depuis son code :

```powershell
.\scripts\start-dev.ps1
```

Le portail s'ouvre dans ton navigateur. Demande ensuite à ton IA, par exemple :

> Fais-moi un film de 20 secondes sur ma boulangerie : 1 240 pains par jour, 7 boutiques, 92 % de clients satisfaits. Regarde d'abord dans l'atelier.

Le film qui a servi à ce guide est dans [`examples/visite-des-effets/`](../examples/visite-des-effets/film.json), et le monde en 3D dans [`examples/visite-3d/`](../examples/visite-3d/film.json).

<details>
<summary><b>Le petit dictionnaire</b></summary>

<br>

| Mot | En clair |
| --- | --- |
| **Rendu** | Le moment où l'ordinateur fabrique la vidéo |
| **Scène** | Un moment du film, avec son décor |
| **Calque** | Une couche de l'image, posée sur les autres |
| **Composant** | Un effet tout prêt, avec des réglages |
| **JSON** | Un fichier texte rangé, lisible par l'ordinateur et par toi |
| **Skill** | Un guide que l'IA lit avant de travailler |
| **Perspective** | Ce qui est loin paraît plus petit |
| **SDK** | Une boîte à outils pour fabriquer quelque chose |
| **Rust** | Le langage du programme qui organise tout |
| **Node.js** | Ce qui fait tourner le moteur de dessin |
| **Bibliothèque** | Du code déjà écrit par d'autres, qu'on réutilise |
| **MCP** | La liste d'outils qu'une IA peut utiliser |
| **FFmpeg** | L'outil qui transforme des images en vidéo |
| **MP4** | Le fichier vidéo final, lisible partout |

</details>

Pour aller plus loin : [l'architecture](ARCHITECTURE.md), [les outils de l'IA](MCP_SPECIFICATION.md), [le plan du logiciel](PLAN_LOGICIEL.md).
