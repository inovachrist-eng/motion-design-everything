# Pages et écrans

Une page est bonne quand la personne pressée, sur son téléphone, un jour où tout va mal, arrive quand même à faire ce qu'elle voulait. La beauté lui donne envie ; la logique la garde.

## Ce que la demande implique

Écrire en une ligne **qui vient, pourquoi, et l'action qui compte**. Cette action se voit sans défiler et se fait d'un doigt. Puis dérouler le parcours jusqu'au bout : que se passe-t-il après le clic ?

Penser aux moments que personne ne demande :

- **Vide :** première visite, aucun résultat, liste épuisée. Dire quoi faire ensuite.
- **Erreur :** champ mal rempli, réseau coupé. Dire ce qui ne va pas, à côté du champ, sans effacer ce qui est écrit.
- **Attente et réussite :** un bouton qui travaille, une confirmation qui dit la suite.
- **Extrêmes :** nom très long, prix à zéro, 1 et 1 000 éléments, jour fermé.
- **Mots :** un bouton dit ce qu'il fait (« Réserver une table »), pas « Envoyer ».

Ce qui n'est pas branché (envoi, paiement) ne doit pas faire semblant : proposer un vrai geste, comme un appel ou un message déjà rempli, ou le dire.

## Raconter en défilant

Une page est aussi un récit : une promesse, une preuve, une envie, une action. Chaque section répond à la question que la précédente a fait naître. Si l'ordre des sections peut être mélangé sans perte, il n'y a pas de fil.

## Pour tout le monde, partout

- Conçue à 390 px autant qu'en grand ; aucun défilement horizontal ; cibles de 44 px.
- Contraste de 4,5 pour le texte, clavier et focus visibles, vrais `button`, `a`, `label`, textes d'image.
- Le mouvement s'arrête avec `prefers-reduced-motion`, sans perdre d'information.

## Vite

Images à la bonne taille, dimensions réservées pour que rien ne saute, pas de bibliothèque pour ce que CSS sait faire, animations sur `transform` et `opacity`. **Mesurer** (poids total, temps d'affichage) et donner les chiffres.

Pour aller plus loin sur une interface, le skill `impeccable` du dépôt a des guides détaillés.
