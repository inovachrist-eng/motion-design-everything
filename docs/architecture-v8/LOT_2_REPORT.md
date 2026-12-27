# Lot 2 — Rapport

Date : 2026-12-26. Branche : `mde-v8/lot-2`. **Les trois critères mesurables sont atteints. Le quatrième, « meilleure que la v5 », est validé par l'utilisateur le 2026-12-26.**

| Critère | Résultat |
|---|---|
| Aucune coupe dans la séquence | 0 détectée sur 25 s, et caméra vérifiée image par image sur une séquence de test |
| Objet porté à ≤ 1 px | Oui, mesuré dans Chrome juste avant et à l'arrivée |
| Rendu continu = rendu segmenté (≥ 50 dB) | 603 images : 397 identiques, minimum 73,9 dB |
| Séquence jugée meilleure que la v5 | Oui, « c'est déjà mieux » |

Rendu : 57,6 s pour 603 images en 1080p, soit 0,096 s par image (un seul passage, profil unique, i5-7300U).

## La séquence

`entrainement/3/v8/` (ignoré par Git, sur ce disque seulement) : `project.mde8.json`, `paradoxe-v8.mp4`, `comparaison-v5-v8.mp4`.

1,3 million de milliards de yens → 7 260 Md€ → barre du Japon, puis France → parlement japonais → schéma dette / PIB = 207 %.

- Narration réelle, 25,1 s, 9 beats, chaque entrée calée sur un mot.
- France : 3 460 Md€ fin 2025 ([Insee](https://www.insee.fr/fr/statistiques/8955019)). Japon : chiffre de la narration, non recoupé.
- Photo : Daderot, Wikimedia Commons, CC0, recadrée pour écarter des enseignes. Contenu vérifié par une IA : confirmation humaine attendue.

## Livré

- `packages/mde-stage` : plateau (position, mouvement et dessin séparés), *magic move*, travelling, clips image par image, mesure réelle des textes, rendu et encodage.
- Genres dessinés : `number`, `text`, `quote`, `bar-chart`, `line-chart`, `flow`, `clip`, `photo`. Tout autre genre arrête le rendu avec un message.
- `mde8.mjs render`. Il refuse une narration différente de celle qui a été alignée, et un film qui n'a pas le bon nombre d'images.

## Ce que le moteur a refusé pendant ce lot

- « 207 % » cité dans une phrase où il n'est pas dit.
- Un zoom avant suivi d'un recul : deux inversions en 10 s. Le zoom a été retiré, la règle n'a pas bougé.

Tests : 227 TypeScript réussis, dont 11 nouveaux ; `docs:check` sans erreur.

## Limites

- `clip`, `quote` et `line-chart` sont testés mais pas encore montrés dans un vrai passage.
- La vitesse de la caméra revient à zéro entre deux mouvements ; la reprise de vitesse prévue au § 2 de la spécification n'est pas faite.
- Le cadrage est contrôlé à l'arrivée, pas sur toute la trajectoire. Contraste et masquage : lot 3.
- `rack` ne produit pas encore de mise au point.
- Une seule apparence, définie dans `theme.ts` ; `tokensRef` n'est pas encore lu.
- Pas de bruitages ni de musique. La reprise après un arrêt viendra au lot 3.
