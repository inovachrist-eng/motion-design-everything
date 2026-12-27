---
name: mde
description: Crée ou corrige un film d'animation avec Motion Design Everything — explication technique, présentation de marque ou de produit, documentaire. À utiliser pour toute vidéo en motion design, de l'idée au MP4 livré. Remplace les autres skills MDE.
---

# MDE — faire un film d'animation

Ce skill suffit : les anciens skills du dépôt (`mde-*`, `documentary-director`, `motion-*`, `storyboard-architect`…) y sont fondus, inutile de les lire.

**Règle d'or :** un JSON valide ne prouve rien. Un film est bon quand on l'a **regardé**.

## 1. Choisir la forme selon le but

| But | Ce qui porte le film | À éviter |
| --- | --- | --- |
| **Expliquer** une technique | Un seul schéma qui évolue, le code avant puis après, des noms bruts | Un nouveau panneau par phrase |
| **Présenter** une marque, un produit | Captures du vrai produit, couleurs de la marque, format court | Des formes abstraites à la place du produit |
| **Raconter** le réel (documentaire) | Une vraie image par idée, les chiffres dessinés par-dessus | Des icônes là où une photo existe |

## 2. Choisir le moteur

| Situation | Moteur | Commandes |
| --- | --- | --- |
| Une voix, plusieurs idées, des photos ou vidéos, des chiffres | **Film à voix** `mde/v9` | `mde8.mjs check`, `preview`, `render` |
| Pas de voix, ou un seul visuel précis : courbe à l'échelle, frise graduée, code qui se transforme, visite d'une page, schéma sur mesure | **Page sur mesure** : `customHtmlRef` | `render-artistique.mjs` |

Le film à voix place tout seul les objets, choisit les passages et suit les mots. La page sur mesure laisse tout dessiner, à la seconde près.
Limites du film à voix : il lui faut une vraie narration (jamais de fausse piste muette), sa frise espace les dates régulièrement, ses graphiques n'ont pas de graduations, ses schémas restent petits et son crédit d'image est fixé à 22 px. Quand un de ces points compte, prendre la page.

Détails : [format.md](references/format.md) pour le film à voix, [page.md](references/page.md) pour la page. Exemples prêts à copier : [exemples/voix](exemples/voix/film.json), [exemples/page](exemples/page/film.json).

## 3. Les étapes

1. **Lire** toute la demande et ouvrir chaque fichier fourni, images comprises. Noter les faits, les noms et les chiffres exacts. La demande passe avant ce skill.
2. **Dire l'idée** en une phrase, puis ce que le spectateur doit avoir compris à la fin.
3. **Voix**, s'il y en a une : aligner les mots. L'audio fixe le temps. → [recit.md](references/recit.md)
4. **Découper** : une idée par scène, un seul sujet par instant.
5. **Images** : une vraie image pour chaque lieu, objet ou personne cité, avec sa fiche. → [medias.md](references/medias.md)
6. **Mettre en scène** : cadre rempli, texte lisible sur un téléphone, mouvement qui dit quelque chose. → [mise-en-scene.md](references/mise-en-scene.md)
7. **Contrôler puis regarder** un aperçu. Corriger seulement les scènes faibles. → [qualite.md](references/qualite.md)
8. **Rendre une fois**, quand l'aperçu est bon. Un seul rendu à la fois.
9. **Livrer** : audit du MP4, images prélevées dans le film fini, temporaires supprimés. → [fichiers.md](references/fichiers.md)

## 4. Commandes

Depuis la racine du dépôt. `mde8` = `node --experimental-strip-types --no-warnings scripts/mde8.mjs`, `page` = `node --experimental-strip-types --no-warnings scripts/render-artistique.mjs`.

```text
# Voix (python et modèle : voir l'en-tête du script). L'orthographe vient du texte écrit, les temps viennent de la voix
<python> scripts/align-narration.py voix.wav --model <modèle> --text voix.txt --srt film.srt --out transcription.json

# Film à voix
mde8 check film.json
mde8 preview film.json --out tmp/apercu [--scenes a,b]
mde8 render film.json --audio voix.wav --out sorties/v01.mp4

# Page sur mesure
page --spec film.json --preview-only --preview-dir tmp/apercu --preview-at 1.5,4,8
page --spec film.json --out sorties/v01.mp4 --cache-dir <chemin ABSOLU>

# Toujours, sur le film fini
node scripts/audit-mp4.mjs --mp4 sorties/v01.mp4 --deep
```

Par le MCP : `film_elements`, `film_check`, `film_preview`, `film_render`, `film_status` (film à voix) ; `validate_mde_strict`, `preview_mde_scenes`, `render_mde_project`, `audit_mp4_output` (page) ; `search_stock_media`, `capture_webpage`, `search_icons` (matière). En ligne de commande, un travail lancé par `film_render` ne survit pas à l'appel : ajouter `--follow`, ou utiliser `mde8 render`.

## 5. Interdits

- **Aucun script jetable.** Un film = un JSON, au besoin une page HTML et ses données. Pas de `build.mjs` qui fabrique le JSON : la page lit les données et les mots elle-même, avec `window.MDE`. S'il manque une capacité, le dire dans la livraison.
- Ne jamais inventer un chiffre, une date, une citation ou une source. Une donnée fictive porte la mention « Exemple ».
- Ne jamais retirer un crédit, modifier une fiche de licence, ni contourner un contrôle (`--allow-invalid`) pour faire passer un film.
- Ne jamais retoucher le MP4 après coup avec FFmpeg : corriger la source et relancer.
- Pas de texte de travail à l'écran : « schéma 2D », « scène 3 », nom du moteur, consigne de mise en scène.
- Pas de 3D, de personnage ni d'effet sans raison que l'on puisse dire en une phrase.
- Ne pas télécharger sans connaître la licence, ni sans l'accord de l'utilisateur.

## 6. Avant de dire « terminé »

- [ ] J'ai regardé des images du **film fini**, au début, au milieu, à la fin et à chaque changement.
- [ ] Chaque demande du texte de départ est visible à l'écran.
- [ ] Tout se lit sur une image réduite à la largeur d'un téléphone.
- [ ] Aucun instant n'est vide, figé plus de 3 s ou plein à craquer.
- [ ] Les chiffres et l'orthographe sont identiques à la source.
- [ ] L'audit du MP4 est bon, et ce qui n'a pas pu être vérifié est écrit.

Un style éditorial papier et orange est proposé dans [styles/editorial-tech.md](styles/editorial-tech.md) : seulement si l'utilisateur n'a pas de charte.
