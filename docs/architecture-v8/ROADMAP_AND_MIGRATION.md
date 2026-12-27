# MDE v8 — Feuille de route et migration

- Statut : **validé le 2026-12-26**. Lot 0 réalisé, un critère non atteint : [rapport](LOT_0_REPORT.md). Lot 1 réalisé : [rapport](LOT_1_REPORT.md). Lot 2 accepté par l'utilisateur (« c'est déjà mieux ») : [rapport](LOT_2_REPORT.md). Lot 3 réalisé : [rapport](LOT_3_REPORT.md).
- Dépend de [ARCHITECTURE_V8.md](ARCHITECTURE_V8.md), [HYBRID_RENDER_AND_RIVE_SPEC.md](HYBRID_RENDER_AND_RIVE_SPEC.md) et [SKILLS_V8_BLUEPRINT.md](SKILLS_V8_BLUEPRINT.md).

## 1. Règles du parcours

- Un lot = une branche, un périmètre écrit, des tests, une preuve. Le suivant ne démarre qu'après ta validation.
- Chaque lot garde l'ancienne chaîne utilisable.
- Chaque règle est livrée avec un exemple valide **et** un exemple invalide.
- Aucun test désactivé, aucun seuil assoupli pour passer.
- **Pas de rendu complet avant l'accord sur l'extrait de 90 s.**

## 2. Avant le lot 0

| Prérequis | Pourquoi |
|---|---|
| Sauvegarder le travail en cours dans Git | 79 entrées non committées avant l'audit, dont le moteur v7 : aucun retour arrière possible aujourd'hui |
| Accord sur l'outil d'alignement au mot | Le format v8 repose dessus |
| Droits sur la narration de l'entraînement 3 | Les clips v5 venaient d'une vidéo *Les Échos* ; l'origine de la voix est à confirmer avant toute diffusion |

## 3. Les lots

### Lot 0 — Mesures et filet de sécurité

**But** : pouvoir prouver un gain.
- Banc d'essai reproductible : temps, RAM, disque, écart audio, sur 2D et 3D, 3 passages chacun.
- Images de référence de la v6 et de ce qui reste de la v5.
- Correctifs isolés de l'existant : badge effacé par `reveal`, repli silencieux de FFmpeg, nettoyage du cache avant reprise.
- Test de latence sensible à la charge (`v7-oxide-hybrid.test.ts:106`) déplacé dans le banc d'essai, seuil conservé.

**Accepté si** : écart entre passages ≤ 15 %, tests verts, bug du badge couvert par un test d'image.

### Lot 1 — Noyau : format, IR, validateur

**But** : refuser une mauvaise v6 avant de dessiner quoi que ce soit.
- `packages/mde-core` : schéma, ticks, IR, contrats, linter, diagnostics.
- Alignement de la narration pilote (90 s), relue à la main.
- Adaptateur v5/v6 en lecture.

**Accepté si** :
- la v6 convertie est refusée par au moins 4 règles distinctes ;
- la v5 convertie n'est pas refusée sur ses proportions de registres ;
- chaque code d'erreur a son exemple invalide ;
- 60 min synthétiques compilent en moins de 2 s, hors mesure de texte ;
- 60 min en ticks : écart nul.

### Lot 2 — Plateau continu et Magic Move

**But** : montrer ce que l'ancien moteur ne peut pas faire. **C'est le lot qui décide de la suite.**
- `packages/mde-stage` : plans, boîtes imbriquées, caméra par intention, médias image par image.
- Genres : `number`, `text`, `quote`, `bar-chart`, `line-chart`, `flow`, `clip`, `photo`.
- Une séquence de 20 à 30 s : chiffre → barre → photo → schéma.

**Accepté si** :
- aucune coupe entre les scènes de la séquence ;
- objet porté à ≤ 1 px de sa destination ;
- image identique en rendu continu et segmenté (tolérance validée le 2026-12-26 : au moins 50 dB de PSNR, et aucun objet décalé de plus d'un pixel) ;
- **tu juges la séquence meilleure que la v5.** Sinon on s'arrête et on revoit la conception.

### Lot 3 — Rendu long et contrôle visuel

**But** : tenir 30 à 60 min sans surveillance.
- `packages/mde-render` : segments, journal, reprise, cache épinglé, profils.
- `packages/mde-qa` : mesures sur l'image, `qa.json`, planche-contact.

**Accepté si** :
- arrêt forcé à 50 % puis reprise : aucun segment terminé n'est recalculé ;
- modifier une scène ne recalcule que ses segments et leurs voisins concernés ;
- charge de 30 min : mémoire stable après 5 min, écart audio ≤ 1 image ;
- 10 défauts injectés, 10 détectés.

### Lot 4 — Skills, MCP et extrait pilote de 90 s

**But** : prouver la qualité sur le vrai sujet.
- Trois skills (sans Rive), neuf outils MCP.
- Recherche de médias libres et fiches de licence.
- Les 90 premières secondes de « La dette japonaise est-elle magique ? ».

**Accepté si** : zéro erreur bloquante, tests du § 9 du blueprint réussis, comparaison v5 / v6 / v8 présentée, **et ton accord**.

### Lot 5 — Extensions et retrait de l'ancien

| Sous-lot | Condition |
|---|---|
| 5a. Film complet | Extrait pilote accepté |
| 5b. Rive | Un `.riv` conforme au cahier des charges |
| 5c. 3D courte | Un besoin réel que la 2.5D ne couvre pas |
| 5d. Retrait de l'ancienne chaîne, de `ms-mde-core` et `mde-native` | Un documentaire complet livré en v8, et ton accord avant suppression |

### Dépendances

```text
Prérequis → 0 → 1 → 2 → 3 → 4 → 5a → 5d
                    │
                    └── 5b (rig livré), 5c (besoin prouvé)
```

L'ordre place le plateau (2) avant le rendu long (3) : inutile d'industrialiser une image qui ne convainc pas.

## 4. Migration v5 / v6 → v8

`mde migrate --to v8` lit l'ancien fichier, écrit un **nouveau** projet et un rapport. L'original n'est jamais modifié.

| Ancien | v8 | Traitement |
|---|---|---|
| `scenes[]`, `chapters[].sequences[].scenes[]` | `acts → sequences → scenes` | Automatique ; regroupement en séquences proposé |
| `id` / `key` | `key` | Automatique, doublons signalés |
| `durationSec`, `atSec` | `say`, `on` | Automatique si l'alignement existe ; sinon **à compléter** |
| `atWord: "pilot"` | — | Rejeté |
| Layouts 2D conservés | `kind` équivalent | Automatique, selon une table par layout |
| `cameraMove` | `camera.mode` | Proposition à relire |
| Waypoints `eye` / `target` | — | **Abandonnés** : aucune intention à en extraire |
| `monolith`, piliers | Donnée 2D si une valeur existe | À compléter |
| Callouts | `text` / `number` | Proposition, limitée à un sujet par beat |
| Clips vidéo | `clip` + fiche | Bloqué sans fichier ni licence |
| Personnages SVG | — | À compléter ; aucun équivalent automatique |

**Honnêteté du convertisseur** : il récupère le texte, les données et l'ordre, pas la mise en scène. Un projet converti ne se compile généralement pas tel quel ; le rapport liste ce qui manque.

**Anciens films.** Ils restent rendables par l'ancienne chaîne jusqu'au lot 5d, si leurs fichiers existent encore. Ce n'est déjà plus le cas de la v5 : 12 médias manquent.

## 5. Objectifs chiffrés

« Actuel » vient de l'audit ou des mesures de l'étape 2 ; « cible » est un engagement à vérifier.

| Mesure | Actuel | Cible v8 | Lot |
|---|---|---|---|
| Objets conservés d'une scène à l'autre | 0 | ≥ 40 % des passages liés dans une séquence | 2 |
| Scènes `spatial-world` dans la v6 | 15 sur 15 | 3D ≤ 10 % du temps, sans acteur | 1 |
| Médias réels | v5 : 21,6 % de vidéo ; v6 : aucune vidéo, ≈ 10 % de photos (80,6 s) | 25–40 %, sans acteur | 4 |
| Plan sans événement > 3 s (v5) | 52 scènes sur 52 | 0 hors respirations déclarées | 1 |
| Capture 2D 720p | ≈ 0,115 s par image | Pas plus lent ; ≤ 0,08 s visé | 3 |
| Reprise après arrêt | Ne vérifie rien | 0 segment terminé recalculé | 3 |
| Mémoire | 0,9 Go au plus, films de 10 s | ≤ 2,5 Go, Chrome et FFmpeg compris | 0 puis 3 |
| Écart audio en fin de film | 0 image, films de 10 s | ≤ 1 image | 3 |
| Cache | 2,6 Go, en partie jamais nettoyé | Plafond respecté sans perdre un segment actif | 3 |

La cible de 0,08 s est une ambition, pas une prévision : si elle n'est pas atteinte, le rendu long reste possible.

## 6. Comparaison visuelle v5 / v6 / v8

1. Même narration, mêmes 90 secondes, même taille.
2. v6 rendue par l'ancienne chaîne ; v5 extraite de sa vidéo existante, puisqu'elle n'est plus rendable.
3. Vidéo côte à côte, plus une planche de 30 images prises aux mêmes instants.
4. Notes de 1 à 5 : clarté, continuité, variété, lisibilité, envie de continuer.
5. Le v8 doit gagner sur au moins 4 critères sur 5 et n'être dernier sur aucun.

## 7. Risques

| Risque | Probabilité | Réponse |
|---|---|---|
| Alignement au mot imprécis | Moyenne | Relecture des ancres peu sûres ; contrôle manuel sur 90 s |
| Peu de médias libres pertinents sur l'économie japonaise | Élevée | Test de recherche dès le lot 1 ; documents, cartes et photos comptent aussi |
| Le Magic Move plaît moins que prévu | Moyenne | Décision au lot 2, avant le gros des dépenses |
| Rendu trop lent | Moyenne | Reprise d'abord, optimisation après mesure |
| Aucun rig Rive | Élevée | Déjà pris en compte : profil sans acteur |
| Linter trop strict, contourné comme en v6 | Moyenne | Règles testées sur bons et mauvais exemples ; proportions en avertissement |
| Chantier trop large | Élevée | Arrêt possible après les lots 2 et 4, avec un résultat utilisable |

## 8. Décisions attendues

| # | Question | Proposition |
|---|---|---|
| 1 | Unité de composition = séquence continue ? | Oui |
| 2 | Noyau en TypeScript seul, `ms-mde-core` gelé ? | Oui |
| 3 | Démarrage sans personnage ? | Oui |
| 4 | Médias libres uniquement, avec fiche de licence ? | Oui |
| 5 | Installer un outil local d'alignement au mot ? | Oui, au lot 1, avec ton accord sur le téléchargement |
| 6 | Seuils du profil sans acteur : éditorial 45–65 %, médias 25–40 %, 3D ≤ 10 % ? | Oui, à revoir après l'extrait pilote |
| 7 | Enregistrer le travail actuel dans Git avant le lot 0 ? | Oui |
