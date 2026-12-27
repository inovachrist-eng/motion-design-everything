# Lot 1 — Rapport

Date : 2026-12-26. Branche : `mde-v8/lot-1`. **Les cinq critères sont atteints. La narration du pilote est alignée et acceptée à l'écoute. Lot clos.**

| Critère | Résultat |
|---|---|
| v6 refusée par au moins 4 règles | 8 règles bloquantes distinctes |
| v5 non refusée sur ses proportions | Oui : simple avertissement (éditorial 59,7 % pour 45 % maximum) |
| Un exemple invalide par code d'erreur | Oui ; un test compare la liste des exemples à la liste des codes |
| 60 min compilées en moins de 2 s | 61,3 min en 0,28 s, avec largeurs de texte estimées |
| Aucune dérive sur 60 min | Oui, calcul en entiers à 24, 25, 30 et 60 images/s |

Tests : 216 TypeScript réussis, dont 82 nouveaux ; `docs:check` sans erreur. Rust non relancé : aucun fichier Rust modifié.

## Livré

- `packages/mde-core` : format strict, horloge entière, alignement au texte, résolution des positions, de la caméra et des *magic moves*, contrats, linter, diagnostics.
- `scripts/mde8.mjs` : `check` (projet v8, ou ancien film avec `--legacy`) et `migrate` (écrit un nouveau dossier, ne touche jamais à la source).

## Résultats sur les vrais films

| | v5 | v6 |
|---|---|---|
| Éditorial | 59,7 % | 0 % |
| Médias réels | 21,6 % | 0 % |
| Personnages | 16,3 % | 0 % |
| 3D | 2,4 % | 100 % |
| Scènes avec données reprises | 16 / 52 | 0 / 15 (textes listés dans le rapport de conversion) |

- **La v5 est refusée elle aussi**, pour d'autres raisons : 40 scènes figées plus de 3 s, un plan 3D trop long et sans rôle, une composition répétée trois fois. L'ancien format ne décrit pas toutes les animations internes d'un layout : le nombre de scènes figées est donc un maximum.
- Les surfaces des anciens layouts sont des estimations. Dans la v6, la scène 3D remplit tout le cadre et compte donc comme élément dominant.

## Alignement du pilote

- Outil : `faster-whisper` 1.2.1, modèle `small` (licence MIT), local, dans `D:/CODAGE/mde-tools`. Script : `scripts/align-narration.py`.
- 221 mots pour 90 s, calculés en 33 s sur ce PC avec 2 fils.
- Second passage, découpé et réglé autrement, avec le même modèle : écart médian 0,02 s, 0,094 s au plus pour 95 % des 204 mots communs. C'est une mesure de stabilité, pas une preuve d'exactitude.
- 7 mots mal compris corrigés, 1 début déplacé, 9 mots inventés supprimés (une fausse mention de sous-titres sur des sons d'archives). Les corrections sont déduites du contexte et écrites dans `pilot-90s.corrections.json`.
- 13 mots restent sous 0,6 de confiance, dont « 7 260 ». Ils sont marqués `reviewed` : l'utilisateur a accepté la vidéo de contrôle dans son ensemble (« potable »), sans détailler mot par mot.
- « 207 » : l'attaque réelle est entre 22,1 et 22,3 s, l'outil donne 22,36 s.
- Après 78 s, on n'entend plus la narratrice mais des archives : « Sony » est peu sûr.

## Limites

- **Aucune image n'est produite** : le rendu v8 commence au lot 2.
- La règle des 60 min est testée sur une narration synthétique ; le texte réel n'a été compilé que sur 25 s.
- Positions internes des graphiques simplifiées ; largeurs de texte estimées.
- Masquage du sujet non contrôlé (prévu au lot 3).
- Tout personnage est refusé tant qu'aucun fichier Rive validé n'existe.

## À surveiller au lot 2

Le calage précis de « 207 % » et de « 7 260 » : à revoir sur les premières images.
