# Ranger un film

```text
films/<nom-court>/
  VISION.md           intention, public, ambiance, voulu, refusé, suppositions ; sources des faits
  film.json           le projet : seule source du film
  scene.html          les pages sur mesure, s'il y en a
  donnees/            les chiffres fournis, tels quels
  voix/               voix.wav, voix.txt, transcription.json
  medias/             images retenues, chacune avec sa fiche .media.json
  REPRISE.md          si le travail s'arrête avant la fin (voir plus bas)
  sorties/            v01.mp4, v02.mp4… et les .srt
  tmp/                aperçus, essais, cache
```

Si l'utilisateur donne un autre dossier de sortie, le suivre en gardant ces noms.

- **Noms** : minuscules, chiffres et tirets. Pas de `final`, `final2`, `-avant-photos`.
- **Versions** : `v01`, `v02`… pour les MP4 seulement. L'historique du projet appartient à Git, pas à des copies de fichiers.
- **Jamais de script** dans un film. Un besoin qui revient devient une option d'un outil de `scripts/`, avec un test.
- **Chemins** relatifs au projet, sauf `--cache-dir` qui doit être absolu.
- **Temporaires** : tout va dans `tmp/`, vidé après la livraison. Les morceaux de rendu se refont tout seuls.
- **Ménage** : garder la dernière version et celle que l'utilisateur a validée. Pour supprimer autre chose, montrer la liste, vérifier qu'une copie existe, attendre l'accord.
- **Git** : textes et JSON seulement. Ni vidéo, ni voix, ni image lourde, ni clé.

## Reprendre un travail interrompu

Dès qu'un film dépasse une séance, tenir `REPRISE.md`, **réécrit** à chaque étape finie, vingt lignes au plus : ce qui est fait et vérifié · la prochaine action, précise · ce qui reste ouvert · les décisions prises et leur raison. Celui qui reprend lit ce fichier et `VISION.md`, rien d'autre. Un travail fini n'en a plus besoin.

## Livrer

Dire en quelques lignes : où est le film, sa durée, ce qui a été vérifié, ce qui reste imparfait, les crédits dus.

## Quand Motion Studio est ouvert

Un projet est un dossier, et le portail le montre tout de suite. Crée-le avec l'outil MCP `project_create` : il donne le chemin, avec `medias/`, `voix/` et `sorties/` déjà faits. `workspace` lit ou change le dossier où naissent les projets, seulement si la personne le demande.

Lance le rendu avec `project_render`, puis suis-le avec `project_render_status` : c'est la file que voit la personne. Un film mené par la voix a besoin de `voix/voix.wav`. Les brouillons et les caches vont dans le dossier de données du programme, pas dans le projet.
