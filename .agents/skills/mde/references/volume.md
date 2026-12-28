# Lumière, matière et personnages en volume

Pourquoi une 3D paraît laide : une seule lumière blanche, tout de la même matière, un objet posé dans le vide, une caméra à hauteur de rien. Tout se corrige sans une forme de plus.

## D'abord, faut-il de la 3D ?

Un lieu, un objet, une foule : [scene-3d](scene-3d.md), réglée dans `film.json`, sans code et trois fois plus rapide que `monde-3d` de l'atelier. Une photo existe : la découper en plans, c'est plus vrai et bien plus rapide ([camera.md](camera.md)). Le reste de cette page sert quand on dessine soi-même.

## Lumière

| Rôle | Où | Force |
| --- | --- | --- |
| Principale | de côté, 30 à 60° au-dessus | 100 |
| Remplissage | en face d'elle, teinte opposée | 15 à 30 |
| Contour | derrière le sujet | 40 à 80 |

- **Une lumière chaude, des ombres froides**, ou l'inverse. Jamais gris sur gris.
- Le soleil bas donne le relief. À midi, tout est plat.
- La brume éloigne et sépare les plans ; trop forte, elle efface le sujet. Le sujet reste plus contrasté que le fond.
- Un seul point très lumineux par image : c'est là que l'œil va.

## Matière

Trois choses changent tout : la **rugosité** varie dans la surface, la couleur n'est jamais unie (5 à 10 % d'écart), les arêtes accrochent la lumière (petit arrondi). Pas de blanc pur ni de noir pur : 0,03 à 0,85.

Plastique mat : rugosité 0,4. Pierre 0,9. Métal poli 0,2, et il lui faut quelque chose à refléter. Peau, cire : la lumière passe un peu, bord rouge doux.

## Personnage simple

- Grosse tête (la moitié de la hauteur ou plus) : attachant. Une tête sur sept et demie : adulte réel, difficile à réussir.
- Yeux bas et écartés, un point blanc dans chacun. Clignement de 0,12 s toutes les 2 à 5 s.
- Il **pèse** : ombre de contact, genoux qui plient, regard qui part avant la tête, tête avant le corps.
- De loin ou de dos, une silhouette juste bat un visage raté. Une vraie personne en vidéo bat les deux.

## Caméra

Focale longue (champ de 25 à 40°) pour un objet ou un visage ; large (55 à 70°) pour un lieu. Un avant-plan, un sujet, un fond. Poser la caméra à hauteur d'œil, ou franchement au sol, ou franchement haut.

## Vite, même sans carte graphique

Dans l'ordre de ce que ça rapporte :

1. Ne pas calculer ce qui est vide : borner la scène, sauter le ciel.
2. Calculer à 75 % puis agrandir avec un peu de netteté et de grain.
3. Moins de pas au loin et dans les ombres.
4. Préparer une fois ce qui ne change pas : bruit, relief, signes gravés, dans une image.
5. Un décor presque immobile : une seule image, puis des plans.

Une optimisation n'est gardée que mesurée et regardée : `node scripts/bench-3d.mjs` compare la vitesse et la ressemblance.

Le hasard vient d'une formule sur la position ou l'indice, et le temps de `t` seulement : deux rendus donnent la même image.
