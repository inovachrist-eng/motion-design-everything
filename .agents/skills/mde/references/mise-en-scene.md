# Mise en scène

Des repères qui ont bien marché, pas des lois. Quand la vision du projet demande autre chose (un vide immense, un texte minuscule, un chaos), suivre la vision et vérifier que l'effet voulu se produit vraiment.

## Lisible sur un téléphone (cadre de 1920 × 1080)

| Texte | Taille |
| --- | --- |
| Chiffre ou mot principal | 160 à 320 px |
| Titre | 72 à 110 px |
| Texte, étiquette, code | 40 px au moins |
| Source, crédit | 30 px au moins |

- Une unité est aussi importante que son chiffre : au moins le quart de sa taille.
- Si le texte ne tient pas, **enlever du texte**, jamais réduire la police. Quand un schéma grandit, la caméra se rapproche ou les parties finies s'effacent.
- Contraste de 4,5 au moins. Sur une photo : zone calme, ou voile sombre derrière le texte.
- Marges : 96 px sur les côtés, 64 px en haut et en bas. Les images, elles, vont jusqu'au bord.
- En français : espace insécable avant `: ; ! ? %` et dans `1 240`.

## Remplir le cadre

- Le sujet occupe **au moins les deux tiers** de la largeur ou de la hauteur. Un petit schéma centré dans un grand vide est le défaut le plus fréquent.
- L'espace libre se choisit : il est autour du sujet, pas un coin oublié.
- Un seul sujet à la fois : le plus grand, le plus contrasté. Le reste est atténué ou sorti.
- 3 à 5 éléments actifs au plus.
- Une couleur d'accent, réservée à ce qu'il faut regarder. Une couleur garde le même sens pendant tout le film.
- Varier l'échelle d'une scène à l'autre : gros plan, vue large, texte seul.

## Bouger pour dire quelque chose

- Compléter la phrase « ça bouge parce que… ». Si la réponse est « pour que ça vive », ne pas bouger la caméra : faire évoluer le contenu.
- Il se passe quelque chose au moins toutes les **3 secondes** : une barre pousse, un mot s'éclaire, la caméra rejoint l'idée suivante.
- **Garder l'objet et changer ce qu'il montre** vaut mieux que le remplacer : le point devient barre, le chiffre devient sa part.
- Arriver doucement, sortir deux fois plus vite. Un titre posé ne bouge plus.
- Varier les arrivées : glisser, pousser, se dessiner, se découvrir. Le fondu partout endort.
- Une transition naît de ce qui est à l'écran : on entre dans la photo, la page tourne, l'élément emporte le cadre.
- Aucun objet ne reste sans raison. Dans un film à voix, donner une sortie (`exitMotion`) ou une durée (`until`).

| Caméra | Quand |
| --- | --- |
| `hold` | Il faut lire ou comparer |
| `push` | Un détail devient le sujet |
| `pull` | Le détail reprend sa place |
| `track` | L'idée suivante est à côté |
| `reveal` | Un élément hors cadre change le sens |
| `rack` | Deux plans se répondent |

Du petit texte à lire demande `framing: "close"` : `push` seul ne suffit pas toujours.

## Schémas

- Construits étape par étape, au rythme de la voix ; jamais montrés entiers d'un coup, sauf s'ils sont le point de départ.
- Les flèches touchent leurs boîtes et se dessinent dans le sens de la lecture.
- Même échelle pour ce qui se compare ; un axe commence à zéro, ou le dit.
- Noms et logos nus, sans pastille ni cadre décoratif (`search_icons`).

## Relief

Dans l'ordre : vraie photo découpée en plans (`plans`), superposition et ombre, perspective d'une page, icône en volume. Une vraie 3D seulement si le volume est l'information. Jamais un film tout en 3D.

## Son

Discret, toujours sous la voix. Un son par événement important, pas un par objet.
