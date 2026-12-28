# Showreel, bande démo, film mené par la musique

Ici, pas d'information à faire comprendre : on montre une main et un œil. La méthode reste la même, sauf quatre choses.

## Ce qui change

- **La musique est l'histoire.** `analyze_rhythm` d'abord. Écris une ligne par groupe de quatre ou huit battements : ce qu'on entend, ce qu'on voit.
- **Une idée neuve toutes les deux secondes environ**, et une seule à la fois. Quinze secondes : cinq à sept idées, pas douze.
- **Un fil malgré tout** : un objet, une couleur, qui traverse le film et ferme la boucle. Sans lui, c'est un catalogue.
- « Quelque chose d'inutile sort » devient « ce qui n'étonne pas sort ».

## La construction qui marche, en 32 battements

| Battements | Rôle |
| --- | --- |
| 0 à 4 | Un geste simple et parfait. La première image n'est jamais vide |
| 4 à 8 | Une rafale : un mot par battement, chacun joue son sens |
| 8 à 16 | Un passage du simple au riche, puis un temps suspendu |
| 16 à 24 | Le morceau de bravoure, plus long que les autres : laisse regarder |
| 24 à 27 | L'accélération |
| 27,5 à 28 | **Le silence.** Presque rien à l'image |
| 28 à 32 | Le nom, d'un coup, puis il reste lisible deux secondes |

## Ce qui fait professionnel

1. **Une vraie police, énorme**, deux tiers du cadre. Élément `polices` de l'atelier. Jamais de lettres faites de traits.
2. **Le mot est l'acteur** : WEIGHT frappe, SLICE se coupe, STRETCH s'étire. Élément `mot-qui-agit`.
3. **Le vrai flou de mouvement**, dix à douze images mêlées sur les gestes vifs. `flou` dans `gestes`.
4. **La 3D lisse** : une lumière, un reflet doux, une ombre au contact. Les nuées de petites facettes et les losanges partout lassent tout de suite. Élément `ruban-tisse`.
5. **Chaque passage vient d'un objet** : la balle grossit et devient le fond, les points couvrent l'écran, l'œil du tunnel s'ouvre. Pas deux fois le même.
6. **L'impact tombe sur le coup**, le geste commence avant. Vérifie avec `project_preview` et `around`, douze images qui se suivent.

## Ce qui trahit l'amateur

Un cadre vide entre deux scènes, des compteurs et des codes trop petits pour être lus, des chiffres qui ne mesurent rien, des traits décoratifs, le même geste sur tous les mots, une musique qui commence en fondu alors que l'image frappe.

## Éléments prêts

`mot-qui-agit`, `trame-vivante` (accepte une photo), `nuee-en-mot`, `ruban-tisse`, `tunnel-de-formes`, `finition`, avec les outils `gestes`, `polices`, `relief`, `balle`. Prends-en deux ou trois, règle-les pour ce sujet, et dessine toi-même le geste d'ouverture et la fin : c'est là qu'on te reconnaît.

La bande-son : `"soundtrack": "./voix/musique.wav"` et `"bpm": 128`. Tous les réglages : [film-json.md](film-json.md).
