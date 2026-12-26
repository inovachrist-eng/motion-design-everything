# Lot 0 — Rapport

Date : 2026-12-26. Branche : `mde-v8/lot-0`. **Un critère d'acceptation sur trois n'est pas atteint.**

| Critère | Résultat |
|---|---|
| Écart entre passages ≤ 15 % | **Non atteint** en 2D, sauf dans la série 3 ; 3D hors limite dans la série 3 |
| Tests verts | Oui : 134 TypeScript, 2 Rust (`ms-mde-core`), `docs:check` |
| Badge couvert par un test d'image | En partie : position et taille mesurées dans un vrai Chrome, sans comparaison de pixels |

## Correctifs

| Audit | Changement | Preuve |
|---|---|---|
| V5-01 | La position d'origine d'un élément est lue avant toute animation | Ancien code : 362 px de décalage ; nouveau : ≤ 1 px |
| REN-03 | Un échec d'assemblage ou de mixage FFmpeg arrête le rendu, sans fichier partiel | Tests d'échec et de succès de la fonction commune d'assemblage |
| REN-01 | Nettoyage du cache après le rendu ; scènes du film en cours jamais supprimées | Plafond de 1 Mo : 2 scènes sur 2 réutilisées au second passage |
| REN-04 | Les lots `vbatch-*` sont enfin nettoyés | Test dédié |
| Nouveau | Chrome lancé en mode privé | Première requête : 3,9 s → 1,0 s en médiane (5 essais) |

Le premier rendu complet avec le cache par défaut supprimera les anciens fichiers au-delà du plafond. Ils se régénèrent si leurs sources existent encore.

## Mesures

i5-7300U, 7,9 Go, profil `preview`. Cinq séries de 3 passages, toutes conservées dans `docs/audit-v8/evidence/bench-lot0-serie*.json`.

| Série | Écart 2D | Écart 3D | Particularité |
|---|---|---|---|
| 1 | 49,7 % | 9,7 % | Machine occupée |
| 2 | 26,2 % | 14,2 % | Attente d'une machine calme |
| 3 | 14,5 % | 38,3 % | Chronométrage par phase |
| 4 | 55,1 % | 10,5 % | Chrome en mode privé |
| 5 | 16,9 % | 8,7 % | Navigateur personnel fermé, 3,4 Go libres |

- **Série 4, phase de capture seule** : écart ≤ 10,4 % sur les quatre films. Ce chiffre n'a pas servi à juger le critère. Dans la série 5, il monte à 20,1 % : juger sur la capture seule ne suffirait donc pas non plus.
- **Anomalie non expliquée** : dans la série 4, 8 à 13 s se perdent hors des phases mesurées, sur un film 2D court et les trois films 3D longs. Non reproduit en 4 essais ciblés ni dans la série 5, avec et sans relevé de mémoire. Proxy, polices et relevé de mémoire testés sans effet déterminant.
- Coût par image, selon les séries : 0,076 à 0,099 s en 2D, 0,095 à 0,158 s en 3D.
- Mémoire maximale : 0,9 Go. Écart audio / vidéo : 0 image. Films de 10 s seulement ; rien n'est prouvé pour un long format.

## Constats à traiter plus tard

- **Le rendu n'est pas reproductible au pixel près** : deux rendus identiques diffèrent (60 à 64 dB de PSNR, invisible), même avec `libx264`. Le lot 2 exige une image identique : il faudra une capture reproductible ou une tolérance écrite.
- L'encodeur du profil `draft` change selon la charge (`libx264` ou `h264_qsv`), car sa détection expire après 3 s.
- Sans piste audio maître, `durationSec` est ignoré : l'exemple 01 (6 + 4 s) produit 7,66 s.
- La boucle qui attend `seekTo` abandonne après 50 essais sans erreur.

## Références visuelles

30 images de la v5 et de la v6 aux mêmes instants, planches et storyboards dans `entrainement/3/references-v8/`. Ce dossier est ignoré par Git : il n'existe que sur ce disque.
