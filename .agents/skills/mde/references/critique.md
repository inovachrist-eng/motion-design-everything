# Critiquer, auditer, améliorer

But : que la personne n'ait plus à dire ce qu'on pouvait voir soi-même. Une liste de défauts sans correction lui laisse le travail.

## 1. Regarder pour de vrai

- **Film :** aperçu aux instants qui comptent (arrivées, moment le plus chargé, raccords, dernière seconde), puis une planche du MP4 fini. Écouter ou mesurer le son : un effet prévu peut manquer sans aucune erreur.
- **Page :** l'ouvrir en grand et à 390 px de large, faire le parcours entier, cliquer sur tout, provoquer le vide et l'erreur.
- **Outils verts :** lire ce que le contrôle vérifie vraiment. Il a déjà accepté un titre sorti du cadre et un film sans ses sons.

Décrire d'abord ce qu'on **voit**, comme quelqu'un qui passe. Juger ensuite. Quand c'est possible, faire regarder par quelqu'un qui n'a pas fabriqué (autre session, autre modèle) : l'auteur voit ce qu'il a voulu faire.

## 2. Chercher à trois hauteurs

| Hauteur | Questions |
| --- | --- |
| **L'idée** | Y a-t-il une histoire, ou une suite d'informations ? Une direction, ou un style par défaut ? Le début donne-t-il envie ? |
| **La matière** | Images vraies et précises ? Icônes qui répondent aux mots ? Chiffres justes ? Quelque chose de vivant ? |
| **L'exécution** | Texte coupé, caché, trop petit ; vide non voulu ; retard sur la voix ; lien mort ; état oublié ; lenteur |

Commencer par le haut : polir l'exécution d'une idée faible ne sauve rien. Et toujours se demander **ce qui manque** : c'est ce que les listes de contrôle ne voient pas.

**Trois essais rapides :**

- *Sans les mots.* Cacher tout le texte : l'image raconte-t-elle encore ? Sinon la force est dans la police, pas dans le film.
- *Sans le son.* Puis le son seul. Chacun doit déjà raconter quelque chose.
- *À côté d'un très bon.* Poser le plan le plus faible à côté d'un plan d'un film qu'on admire sur ce sujet. Dire ce qui manque en une phrase, et corriger cela.

Regarder et juger **avant** de lire les alertes des outils : elles attirent l'œil sur les petits défauts.

## 3. Classer et corriger

Écrire court : `où · ce qu'on voit · effet sur la personne qui regarde → correction`.

- **Bloquant :** faux, cassé, illisible, dangereux, demande oubliée, droit manquant.
- **Important :** générique, sans vie, confus, mal raconté.
- **Finition :** le reste.

Protéger d'abord : noter ce qui est fort et vérifier à la fin que c'est encore là. Corriger la cause, puis chercher la même ailleurs. Si trois essais échouent sur un même défaut, changer d'approche ou l'expliquer.

Pour un film, l'ordre des erreurs du validateur : structure, temps, espace, récit, style. Ne pas changer une règle ou un profil pour faire disparaître une alerte.

### « Plus fort », « plus calme »

Une scène plate a presque toujours renoncé à ce que les autres font déjà bien. Pour la rendre plus forte : reprendre le geste, la matière et l'échelle du film à pleine puissance, **un seul mouvement mené jusqu'au bout**, et faire taire ce qui l'entoure. Ajouter des effets, des couleurs ou des polices fait l'inverse. Pour la calmer : enlever ce qui bouge sans raison, garder l'idée. Dans les deux cas, ne pas toucher aux scènes dont personne n'a parlé.

## 4. Recommencer, et savoir s'arrêter

À chaque tour, noter de 1 à 10, avec l'image qui le prouve : accroche · lisible sur un téléphone · mouvement · variété · composition · justesse · accord avec le son. Corriger les **trois plus basses**, regarder de nouveau.

- Continuer tant qu'une note est sous 8. S'arrêter si deux tours de suite ne relèvent pas la plus basse : le problème est plus haut, dans l'idée ou la matière.
- Ces notes servent à choisir quoi corriger. Elles ne se donnent pas à la personne comme une preuve.
- Une scène n'est pas finie parce que son code marche : elle l'est quand son image a été regardée.

De ce qu'on voit à sa cause : [defauts.md](defauts.md).

## 5. Comparer

Même instant, même taille, avant et après côte à côte. Si on hésite sur le gagnant, l'amélioration n'est pas suffisante. Dire ce qui reste imparfait, sans se donner de note.

## Le film fini

`audit-mp4.mjs --deep` (durée, volume, silences, images noires ou figées), des images prélevées à chaque changement, et l'écart entre la voix et l'image : au-delà de 0,2 s, on le sent.
