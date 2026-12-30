# Benchmark MDE : plan de mesure et d'exécution

Écrit le 28 décembre 2026. C'est le premier livrable demandé par [CONSIGNE.md](CONSIGNE.md), gardée mot pour mot.
Un essai sur huit est mesuré : [NEXORA](baseline/B02/rapport.md). MDE n'est pas modifié avant la fin des phases A, B et C.

## 1. Ce que ce PC sait mesurer

Vérifié le 28 décembre, sonde par sonde. Machine : i5-7300U (2 cœurs, 4 fils), 7,93 Go de mémoire, Intel HD 620.

| Mesure | Comment | État |
| --- | --- | --- |
| Tokens : entrée, écrits en cache, lus en cache, sortie | Compteurs du fournisseur, dans le journal de Claude Code | **Mesuré.** Contrôlé sur un ancien essai, deux calculs séparés, mêmes totaux |
| Contexte et son pic | Entrée + cache de chaque réponse | **Mesuré** |
| Compactions, avec taille avant et après | Même journal | **Mesuré** |
| Outils : nombre, échecs, répétitions, durée | Même journal | **Mesuré.** La durée comprend l'attente d'une autorisation |
| Fichiers et skills lus, relus | Cible de chaque appel | **Mesuré** pour les outils de lecture. Une lecture cachée dans une commande demande une relecture |
| Tokens d'une réponse d'outil | Taille du texte, nombre d'images | **Estimé.** Le fournisseur ne donne pas ce détail |
| Processeur, mémoire, moteur 3D de la carte graphique | Un relevé toutes les 10 s | **Mesuré, tous programmes confondus.** Un pic plus court peut échapper |
| Mémoire graphique dédiée | | **Indisponible** : cette carte partage la mémoire du PC |
| Durée du rendu, temps par image, taille du fichier | Suivi du rendu et `ffprobe` | **Mesuré** |
| Images par seconde et images perdues dans l'aperçu | Compteur dans la page | **À instrumenter.** Faux si la fenêtre est cachée : c'est arrivé aujourd'hui |
| Coût en argent | | **Indisponible** : l'abonnement ne facture pas au token |
| Qualité artistique | Notes de 0 à 10 avec une preuve | **Jugement**, jamais présenté comme une mesure |

Les quatre compteurs de tokens restent séparés. Un token lu en cache coûte moins, mais il n'est pas gratuit.

## 2. Tout est gardé dans SQLite

`metrics/benchmark.db`, décrite par [schema.sql](schema.sql) : essais, tokens, outils, compactions, machine, mesures, notes, problèmes, et un journal du travail.
Une session neuve, ou une session dont le contexte a été résumé, reprend avec :

```powershell
node benchmark/mesure.mjs reprendre
```

Git ne garde pas les fichiers `.db`. `node benchmark/mesure.mjs exporter` écrit la même chose dans `metrics/benchmark.json`.

## 3. Ce qui fausserait le résultat

| Piège | Ce qui est fait |
| --- | --- |
| La bibliothèque livrée contient des pièces nées de tes films Showreel et Dark in Nubia. **B01 et B03 partent aidés** | Écrit dans chaque rapport. B02 (NEXORA) est le seul sujet neuf |
| Tes vrais projets Showreel et Dark in Nubia rempliraient la mémoire | Dossier de projets vide et atelier vide au départ |
| Un agent qui a déjà lu cette conversation saurait trop de choses | Une session neuve par essai, dans un dossier hors du dépôt, sans la mémoire de ce projet |
| Un seul essai par case ne dit pas si l'écart est dû au hasard | Un écart de moins de 20 % ne sera pas appelé un gain. Ce seuil est un choix, pas un calcul |
| Le cache du fournisseur peut encore être chaud | Part du cache notée à chaque essai, jamais attribuée à l'atelier |
| La phase B refait les mêmes sujets : l'agent peut retrouver le film entier | Ce qui est repris, adapté ou refait est compté à part |
| Je suis l'auteur d'une partie de MDE, donc mauvais juge | Notes par un agent neuf qui ne sait pas quelle version il regarde, puis **par toi**. Ta note l'emporte |

## 4. Les essais

| Essai | Phase | Sujet | Atelier au départ |
| --- | --- | --- | --- |
| A-B02 | Départ à froid, **essai pilote** | NEXORA | Vide |
| A-B01 | Départ à froid | Showreel | Vide |
| A-B03 | Départ à froid | Dark in Nubia | Vide |
| B-B01, B-B02, B-B03 | Réutilisation | Les mêmes | Rempli par les trois premiers |
| C-vide | Autre projet | ABYSSE | Vide |
| C-plein | Autre projet | ABYSSE | Rempli par les trois premiers |

**C-vide contre C-plein est l'essai qui dit si l'atelier sert à quelque chose** : même sujet, même version, seule la mémoire change.
Chaque départ à froid utilise son propre atelier vide. Les trois mémoires sont réunies avant la phase B.
Les sujets sont dans [prompts/](prompts/). B01, B02 et B03 sont copiés mot pour mot. C01 (ABYSSE) a été écrit ici, avant tout essai : profondeur et particules comme B03, une identité différente.

## 5. Déroulé d'un essai

1. Version figée : un commit, et le programme compilé depuis ce commit.
2. Dossiers neufs, programme lancé à part, ta vraie installation n'est pas touchée.
3. Sonde lancée, puis session neuve avec le sujet exact et les outils MCP. Même modèle et même réglage à chaque fois.
4. L'agent travaille seul. S'il échoue, l'échec est gardé avec sa cause.
5. Journal importé, film vérifié image par image, code relu, puis notes.

## 6. Ce que cela coûte

Les 50 anciens sous-agents donnent un ordre de grandeur. Les neuf plus longs ont pris 11 à 61 minutes chacun, avec 1,9 à 5,9 millions de tokens lus en cache et 23 000 à 62 000 produits.
Pour huit essais, cela ferait **1 h 30 à 8 h** et **15 à 47 millions de tokens lus en cache**. C'est une estimation, sans doute basse : ces tâches étaient plus petites que tes sujets.
Le pilote seul donnera le vrai chiffre. On décide de la suite après lui.

## 7. Étapes

| Étape | Contenu | État |
| --- | --- | --- |
| 1 | Plan, sujets, base SQLite, outil de mesure | **Fait** |
| 2 | Figer la version (`c76963b`), préparer les dossiers : `preparer.mjs` et `regles.txt` | **Fait** |
| 3 | Pilote A-B02 : [rapport](baseline/B02/rapport.md) | **Fait** |
| 4 | A-B01 et A-B03 | À faire |
| 5 | Phase B, puis C-vide et C-plein | À faire |
| 6 | Causes, priorités P0 à P3, rapport final | À faire |
| 7 | Une amélioration à la fois, remesurée | À faire |

## 8. Déjà vu en préparant, à corriger après la mesure

- La base SQLite du programme est presque vide. Sur l'installation, seules deux tables de rendu ont des lignes (1 et 5).
- `agent_sessions`, prévue pour les tokens de chaque session, n'est écrite par aucun code. `metric_samples` non plus : le code sait seulement la nettoyer.
- L'atelier vit dans des fichiers, pas dans SQLite. Un index SQLite est une amélioration à essayer, avec mesure avant et après.
- La sonde est relevée toutes les 10 s parce que la lecture complète de la carte graphique prenait 9 s ; la version légère en prend 1 à 3.

## 9. Refaire un essai dans GitHub Actions

Ajouté le 30 décembre 2026, pour mesurer la 0.7.0 (`.mdsl` seul) contre [la mesure du 28 décembre](baseline/B02/mesures.json).
Le workflow [benchmark.yml](../.github/workflows/benchmark.yml) prend une version **publiée** (le zip Linux d'une release, vérifié par son empreinte), prépare l'essai hors du dépôt avec `preparer.mjs`, puis :

| Mode | Quand | Ce qu'il fait | Coût |
| --- | --- | --- | --- |
| `sans-ia` | Chaque pull request qui touche `benchmark/`, ou à la main | Lance le programme, vérifie les outils de l'IA (`verifier-machine.mjs`), rejoue les mesures sur des données d'essai, fait un rendu complet sans IA | Gratuit : dépôt public |
| `essai` | À la main seulement : Actions > Benchmark > Run workflow | Une session Claude Code neuve reçoit le sujet mot pour mot puis `regles.txt`, et travaille seule. Journal importé par `mesure.mjs`, vidéo lue par `ffprobe`, tableau par `comparer.mjs` | Ton abonnement, ou la clé d'API au token |

Le mode `essai` demande un secret du dépôt (Settings > Secrets and variables > Actions) :

- `CLAUDE_CODE_OAUTH_TOKEN` : créé sur ton PC par `claude setup-token`. Payé par l'abonnement, comme le 28 décembre. Il passe en premier s'il existe.
- ou `ANTHROPIC_API_KEY` : facturé au token. Le champ `plafond` arrête la session au-delà de ce montant.

Ce qui reste comparable au 28 décembre : le sujet, les règles, le modèle, les quatre compteurs de tokens, les outils, les aperçus et les écritures du film.
Ce qui ne l'est pas : la machine (4 fils, 16 Go, **aucune carte graphique** contre l'i5 et sa HD 620), donc le rendu, la mémoire et une partie de la durée ; la version de Claude Code ; les autorisations (aucune attente ici, des clics sur le PC) ; et le 28 décembre, deux questions de la personne pendant l'essai.
Le dépôt est public : les journaux et les artefacts de l'essai se lisent par tous. Rien de secret n'y est écrit, la clé reste dans les secrets.
