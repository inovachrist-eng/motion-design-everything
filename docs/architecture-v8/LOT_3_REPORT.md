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

Le pilote de 25 s passe de 57,7 s à 13,9 s. Dans les profils `draft`, `preview` et `production` :
- Chrome dessine la page dans un canevas et l'encode lui-même en H.264 sur la puce graphique : aucune image ne sort de la page ;
- une page inchangée n'est pas redessinée ;
- sans puce compatible, le rendu revient seul au JPEG + x264. Le profil `final` reste sans perte (PNG + x264).

Contre l'original sans perte : 49,6 dB pour la puce, 48,8 dB pour l'ancien réglage x264. Le brouillon et l'aperçu sortaient à la mauvaise taille : corrigé (640 × 360 et 1280 × 720).

### Le documentaire complet (12 min 51 s, 1080p, Intel HD 620)

18 522 images en 341 s, soit 2,3 fois plus vite que la lecture, 193 beats, 117 scènes, 35 % d'images réelles, aucune erreur.

| Étape | Temps | Part |
| --- | --- | --- |
| Dessin et encodage dans Chrome | 275,3 s | 81 % |
| Assemblage et son | 25,4 s | 7 % |
| Mise en paquets des segments | 14,0 s | 4 % |
| Vérification des segments | 10,1 s | 3 % |
| Compilation, chargement, liste des sons | 2,5 s | 1 % |
| Reste, dont le contrôle des images | 13,9 s | 4 % |

Ajouts demandés par ce film : anneau, frise, icônes (Lucide, ISC), zone de titre `top`, intermèdes, titres qui prennent la plus grande taille possible. Un cadrage `wide` ne zoome plus.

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
