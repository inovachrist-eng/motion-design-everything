# Historique des entraînements de MDE

MDE progresse en refaisant un même film jusqu'à ce qu'il soit bon. Cinq niveaux, cinq buts différents.
Seule la dernière version de chaque niveau garde sa vidéo. Les autres sont racontées ici.

| Niveau | Sujet | Ce qu'on apprenait | Dernière version |
| --- | --- | --- | --- |
| 1 | Pourquoi l'IA réécrit tout en Rust | Expliquer une idée technique avec des schémas, au rythme d'une vidéo de référence | v4, 9 min 23 s |
| 2 | Tailwind CSS v4, l'histoire d'une hérésie | Fabriquer un film court avec une marque, du code, des données et de vrais sites | v8, 1 min 32 s |
| 3 | La dette japonaise est-elle magique ? | Tenir un documentaire long avec de vraies images | v9, 12 min 51 s |
| 4 | Le Bibliobus des Collines, en cinq chiffres | Faire un film avec le MCP seul, sans accès au code | v1, 20 s |
| 5 | Le point sur les i | Montrer toutes les techniques de MDE autour d'une seule idée, par le MCP | v1, 1 min |

## Niveau 1 : l'explication technique

La référence montre un schéma nouveau toutes les trois à quatre secondes, sur fond papier.

| Version | Ce qui a été essayé | Ce qu'on en a retenu |
| --- | --- | --- |
| v1 | 24 scènes, surtout des cartes de texte | La voix fixe la durée du film. Des cartes ne font pas une explication. |
| v2 | Logos officiels, code coloré, schémas animés | Un schéma dit plus que des cartes. Les fonds colorés rendaient des titres illisibles. |
| v3 | 60 scènes, bruitages, 16 modèles de scène | Six à huit modèles tournaient en boucle : 60 scènes, mais peu d'idées. |
| **v4** | 25 scènes uniques, une palette unique, contrôle bloquant | Mieux vaut 25 scènes différentes que 60 répétées. |

**Reste à améliorer :** les schémas occupent une petite partie de l'image. La référence les affiche plus grands, avec des objets plus variés.

**À garder dans le skill :** schémas pour les mécanismes, code avant et après, logos nus, une seule couleur d'accent.

## Niveau 2 : la marque et le produit

| Version | Ce qui a été essayé | Ce qu'on en a retenu |
| --- | --- | --- |
| v1 | 9 minutes, 24 scènes, voix de synthèse | Trop long pour ce que l'image avait à montrer. |
| v2 | 8 scènes, premières photos, visite d'un site | Le film court gagne en force. Aucune vidéo n'a été rendue. |
| v3 | Vidéo de 1 min 54 s, sous-titres incrustés | Rendu en 720p seulement. |
| v4 | Même contenu en 1080p, sans sous-titres | Mieux rendre ne change pas la mise en scène. |
| v5 | Palette de la marque écrite dans le projet, 12 scènes uniques | Une charte se décrit dans les données, pas dans le code. |
| v6 | Projet séparé en style, vision et scénario ; graphique ; sites réels | Des données et des captures réelles rendent le propos crédible. |
| v7 | Chiffres repris à la source (npm, Tailwind), titres lisibles, sous-titres, photos signalées comme générées par IA | Un chiffre à l'écran se vérifie avant le rendu : la v6 annonçait 5× au lieu de 3,8×. |
| **v8** | Récit refait autour de l'histoire vraie de son créateur, 12 vraies vidéos, icônes calées sur la voix, une feuille de style qui traverse le film | La v7 était exacte mais sans vie : il faut des gens, une histoire, et une image par phrase. |

**Reste à améliorer :** un titre blanc sur fond clair est illisible dans la scène de code. La scène 3D n'explique presque rien.

**À garder dans le skill :** charte déclarée une fois, captures de vrais sites, données dans un fichier à part, format court.

## Niveau 3 : le documentaire

| Version | Ce qui a été essayé | Ce qu'on en a retenu |
| --- | --- | --- |
| v1 | Pilote d'une minute, personnages dessinés | Le style japonais fonctionne. |
| v2 | Film arrêté à 3 min 28 s par un chemin audio mal lu | Comparer la durée du film à celle de la voix. |
| v3 | Film entier, sans aucune vraie image | Des chiffres étaient faux et 34 passages restaient figés. |
| v4 | Chiffres corrigés, calage sur la voix réelle | Vérifier les faits avant de dessiner. |
| v4.1 | Essai non rendu | Étape de travail vers la v5. |
| v5 | 52 scènes, contrôles plus stricts | Zéro erreur technique, mais l'image reste celle d'un diaporama. |
| v6 | Tout en 3D | Des blocs dans le vide ne racontent rien. Le tout-3D est abandonné. |
| v7 | Pas de film : c'est un numéro de moteur | |
| v8 | Nouveau moteur, objets calés sur les mots | Synchronisation notée 7/10, visuel 4/10 : trop vide, un seul type de passage. |
| **v9** | Photos et vidéos libres partout, profondeur, huit passages | La méthode à reproduire. |

**À garder dans le skill :** une vraie image par idée, objets calés sur la voix, aperçu regardé avant chaque rendu.

## Niveau 4 : le MCP seul

| Version | Ce qui a été essayé | Ce qu'on en a retenu |
| --- | --- | --- |
| **v1** | Une IA neuve, hors du dépôt, avec les seuls outils MCP : 81 sur 100 | Le skill donné par le MCP suffit pour un film juste, avec une idée : la scène suivante est peinte dans un livre où l'on plonge. |

**Ce que l'essai a corrigé dans MDE :** quand le PC est saturé, l'aperçu attend, puis dit pourquoi il s'arrête.

**Ajouté au skill :** une foule trop dense devient une texture ; mieux vaut moins d'objets au premier plan, reconnaissables.

## Niveau 5 : toutes les techniques, une seule idée

| Version | Ce qui a été essayé | Ce qu'on en a retenu |
| --- | --- | --- |
| **v1** | Une boule orange est le point du i de chaque mot, en toile 2D, moteur 3D, WebGL, vraies vidéos et 150 000 points | Un objet qui traverse tout tient ensemble des images très différentes. Le mot écrit ce que la technique fait. |

**Ce que l'essai a corrigé dans MDE :** le MCP accepte d'écrire un fichier `.wgsl`. Une vidéo insérée dans une scène marche au rendu final, sans image blanche au début et sans saccade.

**Ce qui manque encore :** un mot en volume, sa déformation, et des formules pour les sauts. Voir [mde-langage.md](../docs/architecture/mde-langage.md).

## Leçons communes

1. **Un contrôle réussi ne prouve pas qu'un film est beau.** La v5 du niveau 3 et la v6 du niveau 2 n'avaient aucune erreur.
2. **La répétition se voit plus que le manque d'effets.**
3. **La forme dépend du but** : schémas pour expliquer, marque et captures pour un produit, vraies images pour un documentaire.
4. **Un film se corrige scène par scène**, pas en recommençant tout.

## Droits

- **Niveaux 1 et 3 :** la voix vient de la vidéo de référence. Ces films servent à l'entraînement et ne peuvent pas être publiés avec cette voix sans l'accord de son auteur.
- **Niveau 2 :** les quatre photos sont générées par l'IA de Google (c'est écrit dans les fichiers) et le film le dit. Aucun texte de Microsoft n'autorise clairement la publication de la voix Edge : la version à montrer est sans voix, avec sous-titres.
- **À montrer :** le niveau 2 sans voix, et un extrait muet de 40 s du niveau 3, sans portrait. Le niveau 1 reste en local.
- Les projets JSON des niveaux 1 et 3 reprennent aussi ce texte. Ils restent sur l'ordinateur.
