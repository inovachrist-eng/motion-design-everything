# Contrôler, regarder, corriger

## 1. La machine

`mde8 check` ou `validate_mde_strict`. Corriger la **cause** de chaque erreur, dans l'ordre : structure, temps, espace, récit, style. Lire aussi les alertes. Ne jamais changer une règle ou un profil pour faire disparaître une erreur. Le contrôle ne voit pas tout : il a déjà accepté un titre sorti du cadre et un crédit caché.

## 2. L'œil

Faire un aperçu aux instants qui comptent, **pas seulement au milieu** : juste après chaque arrivée, au moment le plus chargé, juste avant chaque sortie. Puis ouvrir les images et, pour chacune :

1. Décrire ce qu'on voit en une phrase, comme quelqu'un qui ne connaît pas le projet. Est-ce l'idée de la scène ?
2. Comprend-on sans le son ? L'œil va-t-il d'abord au sujet ?
3. Quelque chose est-il coupé, caché, trop petit, superposé, en trop ?
4. Regarder la planche réduite à 400 px de large : lit-on encore tout ?
5. Entre deux images voisines, voit-on un changement utile ?

## 3. Noter les défauts

`seconde · où · problème → correction`

- **P0**, bloque la livraison : faux chiffre, texte coupé ou illisible, demande oubliée, crédit absent.
- **P1**, à corriger : cadre vide, scène figée, mauvais sujet mis en avant, retard sur la voix.
- **P2**, si le temps le permet : finition.

Corriger **seulement les scènes fautives**, avec la plus petite modification qui traite la cause, puis refaire l'aperçu de ces scènes. Après trois essais sur le même défaut, s'arrêter et l'expliquer.
Ne pas se donner de note : dire ce qui reste.

## 4. Le film fini

- `audit-mp4.mjs --deep` : durée, son, images noires ou figées.
- Prélever des images dans le MP4 et les regarder ; vérifier l'image d'un mot important au moment où il est dit.
- Écart entre la voix et l'image : 0,2 s au plus.
