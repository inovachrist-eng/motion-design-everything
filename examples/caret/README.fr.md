[English](README.md) · **Français**

# Caret, écrit deux fois

La vidéo en haut du [README principal](../../README.fr.md), une minute. Le même film est ici dans les deux formats, pour montrer pourquoi MDE est passé du JSON à son propre langage.

- [`mdsl/`](mdsl/film.mdsl) : le film tel qu'il est écrit, avec ses composants, son tableau et sa musique. La vidéo a été rendue à partir de lui.
- [`json/`](json/film.json) : le même film en JSON. **Il n'est là que pour comparer** : MDE n'accepte plus un film écrit ainsi, et rien dans le projet ne lit ce fichier.

| | `film.json` | `film.mdsl` |
| --- | --- | --- |
| Lignes | 2 989 | 161 |
| Caractères | 100 435 | 7 137 |
| Caractères sans les retraits du JSON | 45 526 | 7 137 |
| Lignes pour les quatre-vingts dominos | 2 162 | 16 |
| Endroits où le bleu du curseur est écrit | 16 | 2 |

Mesuré sur ces deux fichiers.

## Pourquoi on a changé

**1. Une seule idée s'écrivait quatre-vingts fois.** En JSON, chaque domino est un bloc de 27 lignes, avec sa position déjà calculée :

```text
"position": [1.8967823333377463, 0.03, 0.30721170214986065],
"tourne": [0, -9.2, 0]
```

Dans `film.mdsl`, un domino est décrit une fois, avec la formule de la spirale, et une boucle fait le reste :

```mdsl
for i in 0..80 {
  include domino { i $i }
}
```

Cent dominos ? Change `80`. En JSON, il faut écrire vingt blocs de plus, ou un programme qui les écrit.

**2. Une valeur n'avait pas de nom.** Ici, `let accent = #1f3dff` donne sa couleur au curseur, à l'objet 3D et aux titres. En JSON, le code est recopié partout, et une copie oubliée passe inaperçue.

**3. Une faute était dure à trouver.** Le langage connaît les noms et les réglages du film. Une lettre oubliée donne la ligne et la correction, avant tout rendu :

```text
film.mdsl:48:36: erreur [nom-inconnu] $acent n'est pas défini
 48 |       matiere { nom laque, couleur $acent }
    |                                    ^
 aide : vouliez-vous dire « $accent »
```

**4. Une IA paie chaque caractère.** Elle relit et réécrit le film à chaque correction. Moins de texte lui laisse plus de place pour les images.

**5. Aucune note n'était possible.** Le JSON n'a pas de commentaires. `film.mdsl` dit pourquoi une caméra bouge, à côté de la ligne qui la fait bouger.

## Ce qui n'a pas changé

Le moteur reçoit toujours du JSON : MDE compile `film.mdsl` en un `film.json` interne avant de dessiner. Les deux fichiers d'ici donnent donc les mêmes images. Ce fichier interne, tu ne l'ouvres jamais et tu ne l'écris jamais.

## Le rendre

Copie le dossier `mdsl/` dans ton dossier Motion Studio et ouvre-le dans la fenêtre, ou depuis le dépôt :

```powershell
cargo build --release -p ms-mde-lang -p ms-scene
node --experimental-strip-types scripts/render-artistique.mjs --spec examples/caret/mdsl/film.mdsl --out caret.mp4
```

Le tableau est *Le Fifre* d'Édouard Manet (1866), dans le domaine public. La musique a été calculée pour ce film. Les polices sont sous licence OFL, dans `mdsl/atelier/polices/`.
