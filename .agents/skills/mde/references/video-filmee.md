# Vidéo filmée : la personne parle, tu dessines autour

La personne donne une vidéo d'elle. Elle attend un montage qu'elle n'aurait pas su faire : sa vraie voix, son vrai visage, sans temps mort, et des images qui montrent ce qu'elle dit au moment où elle le dit.

Elle est le sujet. Le dessin sert sa phrase ; il ne la recouvre pas.

## 1. Préparer

`project_prepare_video` avec le chemin de sa vidéo. Il enlève les blancs, garde sa voix, découpe en passages d'une scène, écrit un film.json qui se lit déjà, et rend une planche quadrillée.

- **Lis la planche :** chaque carreau vaut un dixième. Le milieu du visage donne `visage: { "x": 0.5, "y": 0.4 }`, à mettre dans chaque `presentateur`.
- **Relis ce qui est dit** (`passages[].dit`). Une phrase ratée ou répétée : relance avec `remove`. Une respiration utile coupée : `keep`. La vidéo d'origine n'est jamais touchée.
- **Les mots.** `mots.par` dit d'où ils viennent. `entendus` ou `donnes` : `$voice.mot` tombe juste. `repartis` : à un dixième de seconde près, parfois une demi-seconde ; regarde avant de caler un choc. `aucun` : demande à la personne son texte, ou si le programme d'écoute peut être installé (`install_hearing`, 199 Mo, une fois, la voix reste sur l'ordinateur). Jamais sans son oui.
- `pause: 0.45` donne un rythme vif. Pour un récit calme, 0,8.

## 2. Écrire la partition

Une ligne par phrase, avant de toucher à film.json :

`ce qu'elle dit · ce qu'on montre · où elle se tient · le mot qui déclenche`

| Elle dit | Montre | Elle se tient |
| --- | --- | --- |
| quelque chose à quelqu'un, une émotion, un aveu | rien : elle, et ses mots | `plein`, ou `serre` pour la phrase qui compte |
| un chiffre | `grand-chiffre`, ou `courbe` s'il évolue | `gauche` |
| un écran, un geste dans un logiciel | `ecran-montre`, sa vraie capture | `bulle` |
| du code, une commande | `code-qui-s-ecrit`, trois à six vraies lignes | `gauche` |
| un avant et un après | `avant-apres` | `parti` |
| un son, sa voix, une musique | `onde-sonore` | `bulle` |
| la phrase à retenir | `carton`, un à cinq mots | dessous, elle parle toujours |
| un lieu, une époque, une foule | `scene-3d`, une vraie photo | `parti`, puis elle revient |
| un objet, une idée à elle | dessine-le, sur mesure | `gauche` ou `droite` |

**La plupart des phrases n'ont besoin de rien.** Un dessin toutes les 4 à 8 secondes suffit ; entre deux, son visage porte le film.

## 3. Monter

```json
"layers": [
  { "use": "fond", "props": { "couleur": "$data.style.couleurs.plan", "vers": "$data.style.couleurs.fond" } },
  { "use": "presentateur", "props": { "video": "$assets.moi-2", "visage": { "x": 0.5, "y": 0.42 }, "coupes": [3.23, 5.57],
      "cadres": [{ "a": 0, "cadre": "plein" }, { "a": 3.1, "cadre": "gauche" }, { "a": 7.9, "cadre": "serre" }] } },
  { "use": "code-qui-s-ecrit", "de": 3.3, "a": 7.8, "props": { "code": "…", "x": 0.45, "largeur": 0.52, "regards": [{ "a": "$voice.blancs", "lignes": [2] }] } },
  { "use": "sous-titres", "props": { "forts": ["blancs"], "x": 0.5 } }
]
```

- **Garde `coupes`.** À chaque blanc retiré, le cadre se resserre ou s'élargit un peu : le saut devient un choix.
- **Le dessin arrive 0,1 à 0,2 s avant le mot**, jamais après. Elle se pousse d'abord, il entre ensuite, il part avant qu'elle revienne.
- Un seul dessin à la fois. Pendant un `carton`, ou quand l'écran écrit déjà la phrase, `sous-titres` se tait (`cacher`).
- Un `fond` sous elle : il apparaît dès qu'elle laisse la place.
- Le premier plan est elle, en train de dire la phrase la plus forte. Pas de titre animé avant.
- Vertical (9:16) : `haut` et `bas` à la place de `gauche` et `droite`. Garde libres le cinquième du bas et le bord droit : le téléphone y pose ses boutons.
- **Sa voix passe devant.** Une musique reste 18 à 20 dB dessous ; un bruitage seulement quand quelque chose de grand se pose.

## 4. Un style qui change en un fichier

Couleurs, tailles et place des mots vivent dans `donnees/style.json`, lus par `$data.style.…`. « Mets-le en plus sombre » devient une ligne, et seules les scènes qui lisent ce fichier se redessinent.

La personne aime le montage de quelqu'un : `study_video` sur le fichier qu'elle a. Il rend le rythme des plans, les couleurs, le mouvement et une planche. **Prends l'allure, pas le contenu :** ni ses images, ni ses phrases, ni sa musique, ni sa signature. Dis à la personne ce que tu as repris et ce que tu as changé.

## 5. Regarder

`project_preview` au milieu de chaque dessin, et juste avant et après chaque déplacement. Puis cinq questions :

1. Le visage est-il entier et bien placé dans chaque cadre ? Rien ne lui passe devant ?
2. Sans le son, comprend-on de quoi elle parle ?
3. Y a-t-il un passage de plus de 8 secondes où rien ne change ? Un de moins de 2 secondes où tout change ?
4. Les mots à l'écran sont-ils exactement les siens ?
5. Est-ce qu'on la reconnaît, elle, ou est-ce le montage de tout le monde ?

## Ce qui ne se fait pas

- Changer son visage, son corps ou sa voix, ou lui faire dire ce qu'elle n'a pas dit. Une coupe qui retourne le sens d'une phrase en fait partie.
- Inventer un chiffre pour remplir un dessin.
- Montrer une autre personne filmée sans savoir si elle est d'accord : demande.
- Le dessin **derrière** elle n'existe pas encore : il faudrait la détourer image par image. Dis-le si on te le demande.
