# Moins de tokens, moins d'attente : plan et vérification

Écrit le 28 décembre 2026, après deux films du benchmark (NEXORA et ABYSSE, atelier vide). Demandé et validé par la personne : P0, P1, P2.

## Où passe le temps

| Minutes | NEXORA | ABYSSE |
| --- | --- | --- |
| L'IA réfléchit et écrit | 10,9 | 8,2 |
| Aperçus | 8,6 | 4,1 |
| Rendus finaux | 2,6 | 4,2 (deux) |
| Commandes : son, scripts, contrôles | 1,4 | 3,0 |
| Autres outils | 1,3 | 0,5 |
| **Total** | **24,7** | **20,1** |

Le moteur 3D agit sur les deux gros postes. L'IA ne réécrit plus de shaders, donc elle écrit moins. Le dessin se fait sans navigateur, donc aperçus et rendus attendent moins.

## Le plan

`scene-hdr` n'est pas un second moteur : c'est le moteur 3D du projet (`crates/ms-scene`), agrandi, avec un départ sur fond sombre.

| Lot | Travail | Preuve attendue | Où en est-on |
| --- | --- | --- | --- |
| P0 | Points, traits et voiles réglés en JSON ; forme écrite à la main ; vrai flou de mouvement | NEXORA refait, comparé à l'aveugle | **Plus rapide, mais moins beau : preuve non obtenue.** 74 s au lieu de 2,6 min, aperçu de 15 images en 13 s. La personne juge l'original bien plus beau, et les images en pleine taille le confirment : fil de fer pauvre aux traits hachés, bande lumineuse épaisse et plate, bords en escalier, traits de données coupés net, fond sans air ni profondeur. Les deux temps ne se comparent donc pas à qualité égale. Pas de comparaison à l'aveugle : les deux se reconnaissent. Sources : `benchmark/analysis/nexora-scene-hdr/` |
| P0 | `atelier_use` renvoie le mode d'emploi | 0 fichier source lu | **Fait** : note, ligne d'import, fonctions. Pas mesuré sur un film neuf |
| P0 | Méthode : première image tôt, retouches groupées, 10 tours | nombre de tours d'un film neuf | **Écrit** dans la méthode. Pas mesuré |
| P1 | Contrôle du son, aperçus légers | moins de 1 000 tokens par contrôle | **Fait** : `check_sound` répond en 230 caractères environ. Planche et images réduites ; leur coût en tokens n'est pas mesuré |
| P1 | Aperçu raté à froid, faux message « surchargé » | 5 démarrages réussis sur 5 | **Fait** : 5 sur 5, plus 2 sur 2 avec une copie neuve du navigateur. La panne d'origine n'a pas été reproduite : sa cause reste probable, pas prouvée |
| P2 | Mode léger, tous les outils restent disponibles | taille au départ | **Fait** : `MDE_OUTILS=film` dans les variables du MCP. 18 outils et 14 895 caractères, au lieu de 82 et 47 977. `more_tools` rend les autres |
| P3 | Objet de studio en JSON : `profil`, `suit`, cinq matières | un bel objet sans modèle ni code | **Fait** : exemple d'une vingtaine de lignes dans `scene-hdr.md`, dessiné et relu |
| P3 | L'atelier trouve une pièce par sa technique | une recherche « particules » trouve ce qui en dessine | **Fait** : lue dans le code, 40 signes environ dans `techniques.txt`. Testé, pas encore mesuré sur de vrais projets |
| P3 | L'atelier retient les scènes réglées dans `film.json` | une scène du moteur reprise dans un autre film | **Pas fait** : il ne voit que les fichiers de code. C'est la prochaine étape utile, car un film fait avec le moteur a peu de code |
| P2 | Film fabriqué dans une session légère | même film, deux façons | **Pas fait** : demande un film neuf dans une autre session |

## Rust ou JavaScript

Mesuré le 28 décembre 2026 sur le film NEXORA (450 images, 74 s) :

| Travail | Qui le fait | Temps |
| --- | --- | --- |
| Dessiner et encoder les images | moteur Rust, carte graphique, FFmpeg | 60 s |
| Assembler, mixer le son | FFmpeg | 7 s |
| Lire le film, ouvrir la page, voix | Node et Chrome | 5 s |

Le moteur seul, sans Node ni Chrome, met 63 s pour les mêmes scènes : autant. Réécrire le chef d'orchestre en Rust ne ferait donc gagner que quelques secondes. Le temps est dans le dessin, et c'est là qu'il a été repris.

La règle : **tout ce qui calcule est en Rust ; Node transmet.** Les titres et composants React ont besoin d'une page, donc de Chrome : ils restent en TypeScript. Le plus gros fichier `.js` du dépôt (13 962 lignes) vient d'une extension extérieure, `impeccable`.

## Vérifier

1. Chaque lot a ses tests, joués avant de passer au suivant.
2. Le moteur : mêmes images qu'avant sur les scènes qui existent, puis le temps par image.
3. Les deux films de référence restent ceux du programme figé `c76963b`. Le benchmark ABYSSE avec atelier plein se joue sur ce même programme figé : ce chantier ne le fausse pas.
4. Un film neuf, avec le nouveau programme, donne le vrai avant / après : minutes, tours, tokens écrits, tokens relus.
5. Un écart sous 20 % n'est pas appelé un gain.
