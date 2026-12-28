# Le son

Un film muet avec une musique posée dessus se sent tout de suite. Le son se construit avec les images.

## L'ordre

1. **La voix d'abord**, si elle existe : elle donne toutes les durées ([recit.md](recit.md)).
2. Puis les **moments forts** : trois à six dans un film court.
3. Puis la **musique**, choisie ou coupée pour que ses accents tombent dessus.
4. Puis les **lieux** (vent, rue, salle), très bas : ils rendent une image vraie.
5. En dernier les **bruitages**, un par événement important, jamais un par objet.

## Caler

- `analyze_rhythm` rend le tempo, la seconde de chaque battement et les coups les plus forts. Écris `direction.bpm` : chaque composant reçoit `temps`.
- À `b` battements par minute, un temps dure `60 / b` s : 100 → 0,6 s. Couper sur un premier temps, une mesure sur deux ou quatre. Couper sur tous fatigue.
- L'image arrive 2 à 3 images **avant** le coup, pas après : l'œil lit plus lentement que l'oreille.
- Avec une voix, le mot commande et la musique s'adapte. Un écart de plus de 0,2 s se sent.
- Un moment fort s'annonce : montée de 0,5 à 1,5 s, **silence de 0,1 à 0,3 s**, coup, traîne.
- Le silence complet, une fois par film, vaut tous les effets.

## Niveaux

| Élément | Sous la voix |
| --- | --- |
| Musique pendant la voix | 14 à 20 dB de moins |
| Musique sans voix | 6 à 10 dB de moins |
| Ambiance | 22 à 30 dB de moins |
| Bruitage | 8 à 14 dB de moins |

La musique descend 0,2 s avant la voix et remonte en 0,6 à 1 s. Le film entier : −16 à −14 LUFS, crête sous −1 dB. Le mesurer sur le MP4, pas le supposer.

## Fabriquer ou trouver

`atelier_search` avec `kind: "son"` montre ce qui existe déjà, avec son tempo. Où brancher chaque son dans film.json (`soundtrack`, `audioTrack`, `music`, `soundbeds`) : [film-json.md](film-json.md).

Un son trouvé garde sa licence et son adresse ([medias.md](medias.md)). Sans source libre, le calculer : vent = bruit filtré qui respire, eau = bruit plus aigu, tambour = note grave qui descend en 35 ms, corde = boucle de bruit adoucie. La même graine donne toujours le même son.

## Vérifier

Écouter le début, chaque moment fort et la fin. Sans oreille, `check_sound` : volume, crête, silences, fin coupée, et la forme du son en une ligne de chiffres. Pas de script pour ça. Écrire « non écouté » si personne n'a écouté.
