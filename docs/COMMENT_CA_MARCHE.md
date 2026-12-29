<h1 align="center">Comment marche Motion Design Everything</h1>

<p align="center">
  Tu décris une vidéo à ton IA. Ton ordinateur la dessine, image par image, et te rend un MP4.<br>
  Ce guide montre comment, sans rien connaître au code.
</p>

<p align="center">
  <img src="guide-visuel/film-eau.webp" width="100%" alt="Un film court : des montagnes sous la neige, un voilier au soir, une jarre devant une maison, une palmeraie, une ville la nuit, puis les montagnes de nouveau">
</p>

<p align="center"><sub>« Le chemin de l'eau », un vrai film de MDE. Rien n'a été filmé : chaque image est calculée. Ses fichiers sont dans <a href="../examples/le-chemin-de-l-eau/film.json">examples/le-chemin-de-l-eau</a>.</sub></p>

| Tu veux | Va à |
| --- | --- |
| Comprendre en une minute | [L'essentiel](#lessentiel) |
| T'en servir | [1. Commencer](#1-commencer) |
| Savoir qui fait quoi | [2. Le studio](#2-le-studio--qui-fait-quoi) · [3. Les skills](#3-les-skills--le-métier-de-lia) |
| Voir comment une image naît | [4. Le mouvement](#4-comment-une-image-se-met-à-bouger) · [5. Les effets](#5-les-effets-visuels) · [6. La 3D](#6-la-3d-et-la-caméra) · [7. Le trajet d'un chiffre](#7-le-trajet-dun-chiffre-jusquau-film) |
| Ouvrir le capot | [8. Rust, Node.js et le SDK](#8-sous-le-capot--rust-nodejs-et-le-sdk) |
| Une réponse rapide | [9. Questions fréquentes](#9-questions-fréquentes) · [Le petit dictionnaire](#le-petit-dictionnaire) |

## L'essentiel

**1. Tu dis ce que tu veux voir.** Par exemple : « un village au bord du désert, le soir, et la caméra s'approche ».

**2. L'IA l'écrit en quelques lignes**, dans un fichier que tu peux lire :

```json
{ "use": "scene-3d", "props": { "lieu": "village", "moment": "soir", "camera": "avance" } }
```

**3. MDE dessine.** Change un seul mot, `moment`, et la lumière change toute seule : `aube`, `jour`, `soir`, `nuit`.

<p align="center"><img src="guide-visuel/heures-3d.webp" width="100%" alt="Le même village à l'aube, le jour, le soir et la nuit : la lumière, les ombres et le ciel changent"></p>

**4. L'IA regarde le résultat, le critique et le corrige.** Puis MDE assemble les images et le son.

**5. Tu regardes ton film** et tu demandes un changement avec tes mots. Seule la partie touchée est refaite.

## 1. Commencer

| Étape | Ce que tu fais |
| --- | --- |
| **1. Télécharger** | Prends le zip de ton système dans la [dernière version](https://github.com/inovachrist-eng/motion-design-everything/releases/latest) : environ 170 Mo pour Windows, 210 Mo pour Linux. Dézippe-le |
| **2. Installer et ouvrir** | Windows : lance `MotionStudio-Installer.exe`, garde le dossier proposé ou choisis le tien, puis « Ouvrir Motion Studio ». Linux : `./MotionStudio --open` dans un terminal. L'icône MDE arrive près de l'heure ; clique dessus, puis sur « Ouvrir le portail » |
| **3. Relier ton IA** | Dans le portail, page **Connexion IA**, choisis ton logiciel et copie ce qui est écrit. Claude Code, Codex, Cursor, VS Code et d'autres sont prêts |
| **4. Demander** | Parle à ton IA comme à une personne |

> [!NOTE]
> Windows peut afficher « Windows a protégé votre ordinateur » : le programme n'est pas encore signé. Au premier lancement, il télécharge aussi le navigateur qui dessine les films (130 Mo, une seule fois).

**Mettre à jour** : lance le nouvel installeur. Il reconnaît la version en place et garde tes films, ta mémoire et tes réglages. **Désinstaller** : Paramètres de Windows, Applications. Tes films restent.

Une demande qui marche bien donne **le sujet, la durée et les faits** :

> Fais-moi un film de 20 secondes sur ma boulangerie : 1 240 pains par jour, 7 boutiques, 92 % de clients satisfaits.

Tu peux aussi être très court : « une vidéo sur mon pain ». L'IA choisit le reste et te dit ses choix. Ensuite, corrige avec tes mots : « plus lent au début », « la nuit plutôt que le jour ».

## 2. Le studio : qui fait quoi

<p align="center"><img src="guide-visuel/vue-ensemble.svg" width="100%" alt="Toi, l'IA et le portail parlent au programme, qui utilise l'atelier et les moteurs pour fabriquer le MP4"></p>

Imagine un studio de cinéma :

| Dans un studio | Dans MDE | Ce que ça t'apporte |
| --- | --- | --- |
| Le client, qui a l'idée | **Toi** | Tu demandes avec tes mots |
| Le réalisateur, qui écrit les scènes | **L'IA**, par exemple Claude Code | Tu n'écris pas de code |
| L'école où il a appris | **Les skills** | Peu de mots suffisent |
| Son téléphone vers le studio | **Le MCP**, la liste des outils de l'IA | L'IA crée, regarde et rend le film elle-même |
| Le chef de plateau | **Le programme**, `MotionStudio.exe` | Il range les demandes dans une file, pour ne pas étouffer ton ordinateur |
| Les décors déjà prêts | **L'atelier** | Le prochain film part de ce qui a déjà marché |
| Les caméras et le montage | **Les moteurs** | Ils dessinent chaque image, en plat ou en 3D, et ajoutent le son |
| La salle de projection | **Le portail**, une page de ton navigateur | Tu suis le travail en direct |

### Le film : une pile de calques

Un film est un fichier, `film.json`, qui liste des **scènes**. Une scène empile des **calques**, comme des feuilles transparentes.

<p align="center"><img src="guide-visuel/calques.svg" width="100%" alt="Un fond, un objet et un texte se superposent pour donner l'image finale"></p>

On change donc un calque sans toucher aux autres. Et quand une scène change, elle seule est redessinée :

<p align="center"><img src="guide-visuel/cache.svg" width="100%" alt="Quand la scène 3 change, elle seule est redessinée"></p>

### La file : un film après l'autre

<p align="center"><img src="guide-visuel/file-des-rendus.svg" width="100%" alt="Un film demandé attend, est dessiné, puis il est fini ou échoué avec la raison"></p>

Tu peux demander plusieurs films d'un coup. Sur un petit PC, ils passent un par un.

### L'atelier : la mémoire

Il est vide quand tu installes le logiciel, et il se remplit tout seul. À chaque création, il retient ce que l'IA a fabriqué, ce qui a servi ensemble et ce qu'elle a cherché sans le trouver. Plus deux choses servent ensemble, plus leur lien est fort : en trouver une mène à l'autre.

À côté, le logiciel prête sa bibliothèque d'effets prêts à l'emploi. Elle n'encombre pas ta mémoire : un effet n'y apparaît que lorsqu'un de tes films s'en est servi.

<p align="center"><img src="guide-visuel/atelier.svg" width="100%" alt="Réseau d'effets reliés ; Rythme et Dessin servent à beaucoup d'autres"></p>

Ce qui sert souvent reste en tête. Ce qui ne sert plus s'efface peu à peu des recherches, sans être supprimé. Une fiche n'est dite « a fait ses preuves » que si quelque chose le montre.

<details>
<summary><b>Les outils que l'IA appelle, dans l'ordre</b></summary>

<br>

| L'IA appelle | Ce qui se passe |
| --- | --- |
| `project_create` | Le dossier du film est créé ; l'IA reçoit l'essentiel de la méthode, tes goûts et les effets proches du sujet |
| `atelier_use` | Les effets choisis sont copiés dans le film |
| `project_write` | Les scènes sont écrites, puis contrôlées |
| `project_preview` | L'IA **voit** son film à plusieurs instants, et corrige |
| `project_render` | Le film part dans la file |
| `atelier_save` | Ce qui a marché est gardé pour le prochain film |

</details>

## 3. Les skills : le métier de l'IA

Le MCP donne des **mains** à l'IA. Un **skill** lui donne le **métier** : un guide écrit, qu'elle lit avant de travailler. Celui des films s'appelle `mde`. Il a vingt pages, et l'IA n'ouvre que celles qui servent.

<p align="center"><img src="guide-visuel/skills.svg" width="100%" alt="Une demande courte passe par le guide mde, qui n'ouvre que la page utile parmi vingt"></p>

| Ce qu'elle y apprend | Quelques pages | Ce que tu vois à l'écran |
| --- | --- | --- |
| **Raconter** | récit, direction | Un début qui accroche, un moment fort, une fin |
| **Faire bouger** | animation, caméra, mise en scène | Des gestes qui ont du poids, une caméra qui a une raison d'avancer |
| **Dessiner** | dessin, volume, scène 3D | Des objets reconnaissables, une lumière choisie |
| **Faire entendre** | son | Une voix claire et une musique qui lui laisse la place |
| **Se corriger** | critique, défauts | L'IA regarde ses vraies images et corrige le point faible avant de te montrer |

Elle reçoit le bon conseil **au bon moment**, même sans avoir accès au code :

| Quand | Ce que MDE lui donne |
| --- | --- |
| **Le projet est créé** | La méthode, tes goûts et la liste des pages utiles |
| **Elle regarde son film** | Les questions d'un directeur artistique exigeant |
| **Le film est fini** | La façon de te le présenter |

Trois règles ne bougent jamais : aucun chiffre inventé, chaque photo garde sa licence et son auteur, et tes goûts, notés dans `VISION.md`, passent avant les siens.

> [!TIP]
> Un skill est du texte. Une leçon ajoutée sert à tous les films suivants, sans toucher au code.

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

MDE a son propre moteur 3D. L'IA choisit un lieu, une heure et un mouvement de caméra, puis pose des objets. Pas besoin de Blender ni d'un autre logiciel.

<p align="center"><img src="guide-visuel/lieux-3d.webp" width="100%" alt="Dix lieux : désert, temple, pyramides, statue, ville, montagnes, mer, studio, village et forêt"></p>

<p align="center"><sub>Les dix lieux de départ, tels quels : désert, temple, pyramides, statue, ville, montagnes, mer, studio, village, forêt.</sub></p>

| On peut changer | Par exemple |
| --- | --- |
| **L'heure** | aube, jour, soir, nuit |
| **Le temps qu'il fait** | neige, pluie, poussière, braises, brume |
| **Ce qu'on pose dedans** | 32 formes, d'une jarre à une maison, ou un modèle `.glb` trouvé ailleurs |
| **La matière** | or, bois, marbre, eau, une photo à toi |
| **La caméra** | elle avance, recule, monte, longe, tourne autour |

### Pourquoi c'est rapide

<p align="center"><img src="guide-visuel/triangles.svg" width="100%" alt="Avant, chaque point de l'image était cherché un par un ; maintenant la forme est faite de triangles préparés une fois"></p>

C'est la méthode des jeux vidéo. Mesuré sur un portable à puce graphique intégrée, en 1920×1080, sans compter les titres ni l'encodage :

| Scène | Avant | Maintenant |
| --- | --- | --- |
| Désert | 387 ms par image | **40 ms** |
| Pyramides | 140 ms | **36 ms** |
| Temple | 109 ms | **35 ms** |
| Ville | 110 ms | **42 ms** |

Dans un vrai film, les titres et l'encodage s'ajoutent : « Le chemin de l'eau » dure 24 secondes et a demandé environ deux minutes sur ce même PC.

**Ce qu'il ne sait pas faire :** des visages de près, du texte en volume, de la fumée ou du tissu qui vole. Pour ça, une vraie photo ou une vraie vidéo est plus belle.

### Comment la profondeur tient sur un écran plat

<p align="center"><img src="guide-visuel/perspective.svg" width="100%" alt="Deux pains de même taille : le plus proche occupe plus de place sur l'écran que le plus lointain"></p>

C'est la **perspective**. MDE refait ce calcul pour chaque forme, à chaque image. Il ajoute ensuite la lumière et le brouillard, qui efface doucement ce qui est loin.

### Quelle profondeur choisir ?

| Niveau | Ce que c'est | Son nom dans MDE | Quand l'utiliser |
| --- | --- | --- | --- |
| **1. Les plans** | Des images plates, plus ou moins loin | `plans-en-profondeur` | Donner vie à une photo |
| **2. Les cartes** | Des cartes plates qui tournent dans l'espace | `cartes-en-orbite` | Présenter plusieurs choses |
| **3. Les scènes 3D** | Un lieu en volume, avec ombres et reflets | `scene-3d` | Montrer ce qu'on ne peut pas filmer |

> [!TIP]
> Plus de 3D ne veut pas dire plus beau. Le guide de MDE conseille d'abord une vraie photo découpée en plans. La 3D sert quand le **volume** ou le **voyage** apporte quelque chose.

<details>
<summary><b>Deux autres façons, plus anciennes</b></summary>

<br>

**Les petits objets** du moteur des longs documentaires, construits pièce par pièce. Il y en a 16, en voici six :

<p align="center"><img src="guide-visuel/objets-3d.webp" width="80%" alt="Une maison, une usine, des pièces, des personnes, une balance et des marches se construisent en volume"></p>

**Le monde stylisé** `spatial-world`, fait de formes simples que la caméra traverse sans coupure :

<p align="center"><img src="guide-visuel/monde-3d.webp" width="80%" alt="La caméra avance vers une arche, tourne, passe près d'une tour puis arrive devant un grand anneau"></p>

</details>

### La caméra

Il n'y a pas de vraie caméra : c'est un point de vue calculé. Elle peut donc aller partout.

<p align="center"><img src="guide-visuel/gestes-camera.svg" width="100%" alt="Six gestes : avancer, zoomer, glisser, tourner autour, pencher, faire le point"></p>

**Avancer** et **zoomer** se ressemblent, mais regarde le pain. Quand la caméra avance, il grossit plus vite que la montagne : on se déplace. Quand elle zoome, tout grossit pareil : on reste sur place.

Pour une `scene-3d`, un mot suffit : `avance`, `monte`, `longe`, `orbite`. Pour un trajet précis, on pose des points de passage et MDE trace la courbe.

<details>
<summary><b>Diriger la caméra point par point</b></summary>

<br>

L'exemple vient du monde stylisé `spatial-world`. Une `scene-3d` suit la même idée avec `trajet`.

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

</details>

## 7. Le trajet d'un chiffre jusqu'au film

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

## 8. Sous le capot : Rust, Node.js et le SDK

Cette partie est pour les curieux. MDE est fait de deux mondes, chacun pour ce qu'il fait le mieux : **Rust** organise et dessine la 3D, **Node.js** dessine le reste.

<p align="center"><img src="guide-visuel/rust-et-node.svg" width="100%" alt="Rust demande un rendu à Node.js, qui répond avec l'avancement et appelle le moteur 3D pour les scènes en volume"></p>

### Rust : le chef de plateau et la 3D

Rust est un langage qui donne des programmes rapides et légers. MDE en a deux : `MotionStudio.exe`, qui organise tout, et `moteur-3d.exe`, qui dessine les scènes en volume.

| L'avantage | Ce que ça change pour toi |
| --- | --- |
| **Léger** | `MotionStudio.exe` occupe environ 23 Mo de mémoire au repos : il peut rester ouvert toute la journée |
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
| `wgpu` | Dans le moteur 3D : fait travailler la carte graphique, sous Windows comme sous Linux |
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

Une scène est dessinée, rangée sur le disque, puis oubliée. Sur quatre films d'essai, sans 3D, un rendu complet a pris entre 600 et 735 Mo au plus fort, navigateur compris, sur un PC de 8 Go. Le moteur 3D en ajoute quand un film s'en sert : jusqu'à 724 Mo dans nos mesures. Un ordinateur plus puissant dessine plusieurs scènes à la fois, pour aller plus vite.

**Son effet :** l'IA écrit moins, se trompe moins, et un petit ordinateur suffit.

## 9. Questions fréquentes

| Question | Réponse |
| --- | --- |
| **Combien de temps pour un film ?** | Cela dépend de l'ordinateur et du film. Exemple mesuré sur un portable de 8 Go sans carte graphique dédiée : un film 3D de 24 secondes, en 1920×1080, en environ deux minutes |
| **Est-ce que tout reste chez moi ?** | Le film est dessiné et rangé chez toi. Passent par Internet : l'IA, si elle répond en ligne, la recherche de photos, et la voix Edge si tu la choisis (son texte est envoyé à Microsoft) |
| **C'est payant ?** | MDE est gratuit et libre. L'IA que tu relies a son propre prix |
| **Quel ordinateur faut-il ?** | Windows ou Linux. Un portable de 8 Go suffit, une carte graphique va plus vite. Sous Linux, la 3D demande un pilote Vulkan. Mac n'a jamais été essayé |
| **Et si le résultat ne me plaît pas ?** | Dis-le avec tes mots. L'ancien film reste, le nouveau s'appelle `v02` |
| **Où sont mes films ?** | Dans `Vidéos/Motion Studio`, un dossier par film. Tu peux changer d'endroit dans les Réglages |

Pour lancer MDE depuis son code, au lieu du zip : `.\scripts\start-dev.ps1`, expliqué dans le [README](../README.md#travailler-sur-mde).

Trois films à ouvrir et à copier : [le chemin de l'eau](../examples/le-chemin-de-l-eau/film.json) (3D), [la visite des effets](../examples/visite-des-effets/film.json) (la boulangerie de ce guide), [le monde stylisé](../examples/visite-3d/film.json).

## Le petit dictionnaire

| Mot | En clair |
| --- | --- |
| **Rendu** | Le moment où l'ordinateur fabrique la vidéo |
| **Scène** | Un moment du film, avec son décor |
| **Calque** | Une couche de l'image, posée sur les autres |
| **Composant** | Un effet tout prêt, avec des réglages |
| **Skill** | Un guide que l'IA lit avant de travailler |
| **MCP** | La liste d'outils qu'une IA peut utiliser |
| **JSON** | Un fichier texte rangé, lisible par l'ordinateur et par toi |
| **Moteur 3D** | Le programme qui dessine un lieu en volume, avec sa lumière |
| **ms** | Une milliseconde : il y en a 1 000 dans une seconde |
| **Perspective** | Ce qui est loin paraît plus petit |
| **SDK** | Une boîte à outils pour fabriquer quelque chose |
| **Rust** | Le langage du programme et du moteur 3D |
| **Node.js** | Ce qui fait tourner le moteur de dessin |
| **Bibliothèque** | Du code déjà écrit par d'autres, qu'on réutilise |
| **FFmpeg** | L'outil qui transforme des images en vidéo |
| **MP4** | Le fichier vidéo final, lisible partout |

Pour aller plus loin : [l'architecture](ARCHITECTURE.md), [le moteur 3D](architecture/moteur-3d.md), [les skills](architecture/skills.md), [les outils de l'IA](MCP_SPECIFICATION.md), [le plan du logiciel](PLAN_LOGICIEL.md).
