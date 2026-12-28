# A-B02 : NEXORA, départ à froid

28 décembre 2026, version `c76963b`, modèle claude-opus-5-6. Sujet : [B02.txt](../../prompts/B02.txt), mot pour mot. Un seul essai.
Au départ : 0 souvenir, 0 film, 36 pièces de la bibliothèque livrée.

![Une image par seconde de la version 2](planche-v02.jpg)

## Ce que l'agent a fait seul

De 11:14:26 à 11:39:05, soit la première vidéo complète et son contrôle.

| Mesure | Valeur |
| --- | --- |
| Durée | 24,6 min |
| Tokens lus en cache | 4 364 979 |
| Tokens écrits en cache | 252 169 |
| Tokens produits | 86 257, soit 5 750 par seconde de film |
| Contexte au départ, puis au plus haut | 73 856, puis 292 595 |
| Compactions | 0 |
| Appels d'outils, échecs | 84, dont 3 |
| Mémoire du PC, moyenne et pic | 6 088 et 7 064 Mo sur 8 118 |
| Rendu de la vidéo | 2 min 30 pour 450 images, soit 0,33 s par image |
| Vidéo | 1920x1080, 30 images/s, 15,0 s, H.264, 50 Mo, son à −15,8 LUFS |

Pendant l'essai, la personne a posé deux questions à 11:35. L'agent a répondu à côté sans changer le film, puis a écrit une note. Le temps et les tokens en sont un peu gonflés.
À 11:39 elle a demandé pourquoi c'était si long, puis accepté une correction. La version 2 (3 défauts corrigés) n'est donc pas comptée ci-dessus. Avec elle : 33 réponses, 6 762 077 tokens lus en cache, 90 849 produits.

## Où sont passées les 24,6 minutes

| Étape | Minutes | Remarque |
| --- | --- | --- |
| Lire la méthode, chercher, écrire le code | 8,4 | 665 lignes écrites à la main |
| Deux aperçus ratés | 3,8 | Rien à voir avec le film |
| Aperçus, retouches, musique | 9,2 | 18 aperçus réussis |
| Rendu | 2,5 | |
| Contrôle | 0,7 | |

## Problèmes trouvés

| Priorité | Constat | Preuve | Cause |
| --- | --- | --- | --- |
| P1 | Le moteur 3D de MDE n'a pas servi. L'agent a lu la page `scene-3d`, puis a tout écrit en WebGL | Aucun `scene-3d` dans `film.json` ni dans le code | D'après l'agent, il manquait halo, flou de mouvement, métal et milliers de traits |
| P1 | 3,8 min perdues : Chrome n'a pas démarré, puis un aperçu arrêté après 3 min | Journal, 11:22:52 à 11:26:35 | **Pas trouvée.** L'aperçu suivant, réduit à une image, a marché |
| P1 | Le message « ordinateur surchargé » est faux ici | Processeur à 17 % en moyenne à ce moment | `project-files.ts` envoie ce texte pour tout dépassement de temps |
| P2 | Le contexte part à 73 856 tokens avant toute action | Première réponse | Consignes et outils de la session. La part de MDE n'est pas séparée |
| P2 | Première image vue après 12,7 min, première vidéo après 24 min | Journal | Rien dans la méthode n'oblige à montrer tôt |
| P3 | 50 Mo pour 15 secondes | `ffprobe` : 26,5 Mbit/s | Profil `production` |

## Ce que l'atelier a appris

- **Tout seul :** les 4 fichiers du film (`nexora`, `ombres`, `plan`, `composer`) sont entrés comme candidats, avec 10 liens au total.
- **Par l'agent :** une leçon, « Le logo est déjà dans l'objet ».
- **Pas prouvé :** que cela aide le film suivant. C'est l'essai C-vide contre C-plein.

## Qualité

Pas de note chiffrée : elle revient à la personne, puis à un juge neuf. Observations sur les planches :

- **Réussi :** un seul objet du début à la fin, les rainures en X deviennent le X du logo, palette tenue, les 5 scènes demandées sont là.
- **Faible :** de 3 à 4 s, les traits forment un fouillis ; le nom gravé se lit mal ; l'appareil ressemble à une caméra, on ne comprend pas ce qu'il fait.
- **Non vérifié :** la musique, mesurée mais écoutée par personne.
