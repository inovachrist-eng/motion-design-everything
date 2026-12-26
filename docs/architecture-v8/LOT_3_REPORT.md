# Lot 3 — Rapport

Date : 2026-12-26. Branche : `mde-v8/lot-3`. Machine : i5-7300U, 7,9 Go.

| Critère | Résultat |
|---|---|
| Arrêt forcé puis reprise : rien n'est recalculé | Oui. Processus tué après 2 segments sur 3 : 1 seul restait à dessiner |
| Modifier une scène ne recalcule que ses segments | Oui. 1 segment sur 3 redessiné |
| 30 min : mémoire stable, son à ≤ 1 image | Oui. 43 373 images en 1080p, 34 min 55 s. Mémoire moyenne 1 061 Mo puis 1 078 Mo, pic 1 226 Mo. Écart son / image : 0,008 s |
| 10 défauts injectés, 10 détectés | Oui, plus un objet oublié et une image trop agrandie |

## Livré

- **`packages/mde-render`** : segments de 10 s nommés d'après leur contenu, journal `*.render.jsonl`, reprise, nettoyage du cache, contrôle de l'espace disque, quatre profils (`draft`, `preview`, `production`, `final`).
- **`packages/mde-qa`** : 12 contrôles sur l'image réelle, au début, au milieu et à la fin de chaque beat. Sortie : `qa.json` et planche-contact.
- Commandes `mde8.mjs render --profile …` et `mde8.mjs qa`.

Un morceau abîmé sur le disque est repéré par son empreinte et redessiné. Le film est refusé s'il manque une image, si une image est décalée, ou si le son et l'image ne finissent pas ensemble.

## Ce qui est repris de MDE

| Brique existante | Décision |
|---|---|
| Bruitages de `media-use` (licence Pixabay) | **Repris** : glissement de caméra, chiffre qui se pose, élément cité |
| Sous-titres `subtitles.ts` | **Repris**, avec correction d'un arrondi qui pouvait écrire « ,1000 » |
| Palette « Tokyo Washi » de `style-packs.ts` | **Déjà utilisée** par le plateau |
| `audit-mp4.mjs` | **Utilisable tel quel** sur un film v8 |
| Recherche Wikimedia, choix des styles, icônes, frise, cycle, comparaison | **Lot 4**, quand le sujet en a besoin |
| Sons synthétisés de `sfx.ts` | Écartés : les vrais sons sont meilleurs |
| `contrast-guard.ts` | Écarté : il compare deux codes couleur, pas du texte sur une photo |
| Univers 3D, acteurs SVG | Écartés : rejetés par le brief v8 |

## Vitesse

Le pilote de 25 s passe de 57,7 s à 31,5 s :
- une page inchangée n'est plus rephotographiée (251 images sur 603) ;
- les captures sont en JPEG 98 %, sauf dans le profil `final`, qui reste sans perte. Les couleurs moyennes sont identiques à la source.

## Défauts trouvés et corrigés pendant le lot

- L'empreinte des morceaux dépendait du dossier de lancement : tout aurait été recalculé.
- Le crédit photo était trop peu contrasté (4,4 pour 4,5 exigés). Un dégradé le rend lisible sur toute photo.
- Un média remplacé sans refaire sa fiche passait inaperçu : c'est maintenant une erreur (`MDE8_MEDIA_CHANGED`).

## Limites

- Les contrôles repèrent des défauts, pas le manque de goût. La revue humaine reste obligatoire.
- Entre les trois images contrôlées par beat, un défaut bref peut échapper.
- Le film d'essai de 30 min répète le pilote avec des textes différents : il prouve l'endurance, pas la qualité.
- Pas de musique. Le volume de la narration n'est pas corrigé (−18,4 LUFS).
- Un seul navigateur à la fois : un second n'a pas été essayé.
