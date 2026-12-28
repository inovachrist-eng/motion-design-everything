# Skills et mémoire de MDE

Document central. Il dit comment le savoir de MDE est rangé, d'où viennent ses idées, ce qui a été mesuré et ce qui reste à faire. Les règles d'écriture sont dans [SKILLS_SPECIFICATION.md](../SKILLS_SPECIFICATION.md).

## Quatre niveaux de lecture

| Niveau | Ce que l'IA reçoit | Quand |
| --- | --- | --- |
| 1 | La description de `mde` et le chemin court du MCP | toujours |
| 2 | L'essentiel en dix lignes par `project_create`, puis `SKILL.md` et `film.md` d'un coup par `get_skill("mde/methode")` | un film commence |
| 3 | Une page de `references/`, demandée par son nom | un besoin précis |
| 4 | `VISION.md`, `REPRISE.md`, fiches de l'atelier, `film.json` | ce film-là |

Une règle est écrite à un seul endroit. Un test refuse une page que `SKILL.md` n'annonce pas, ou qui dépasse 9 000 octets.

## La mémoire : l'atelier

Vide à l'installation. Trois choses distinctes, trouvées par la même recherche :

| Où | Contenu | Qui l'écrit |
| --- | --- | --- |
| La mémoire de la personne | fiches gardées, usages, recherches sans réponse | l'IA, et le programme |
| Les projets | code écrit à la main, vu comme `candidat` | personne : le programme relit les dossiers |
| La bibliothèque (`packages/atelier-depart`) | composants prêtés par le logiciel | ce dépôt ; jamais copiée dans la mémoire |

La force d'un lien vient des films : 0,2 après un film commun, 0,36 après deux, 0,49 après trois. Un mauvais retour l'affaiblit. Une recherche réveille les voisins sur deux pas, et ce qui est relié à tout réveille peu.

Une connaissance est une fiche `<type>s/<id>/<id>.md`, reliée par `[[liens]]`, lisible dans Obsidian. Son `id` ne change jamais.

| Champ | Sens |
| --- | --- |
| `nom`, `resume`, `mots` | ce que c'est, comment on le trouve |
| `conditions`, `limites` | quand s'en servir, ce qu'il fait mal |
| `besoin` | ce qui est copié avec lui |
| `etat`, `preuve` | `candidat`, `essai` ou `valide` ; ce qui a été vu ou mesuré |
| `version`, `versions/` | l'ancienne version reste sur le disque |
| `journal.jsonl` | usages, bons et mauvais résultats |

Trois garanties, testées dans `crates/ms-films/src/atelier.rs` :

- **« Validé » demande une preuve.** Écrit à la main sans preuve ni bon retour, l'élément reste un essai.
- **Une nouvelle version repart en essai**, sans hériter de la preuve de l'ancienne.
- **Les conditions et les limites se transmettent** à la nouvelle version si elle n'en dit rien.

## Le cycle

Regarder le film → trouver le plus faible → chercher dans l'atelier → corriger → regarder de nouveau → `atelier_feedback` → `atelier_save` si cela peut resservir. Une règle générale va dans une page du skill ; un geste précis va dans l'atelier.

## Les six dépôts étudiés

Étudiés le 27 et 28 décembre 2026, dans leur code et pas seulement leur présentation. Les quatre premiers ont été lus en entier. Taste Skill et Impeccable sont faits pour des sites web et très gros : ont été lus leur guide principal et, au moins pour leurs règles principales, les pages sur l'histoire, l'idée d'image, le dessin, l'écriture, le mouvement, la création, la critique et l'amplification. Leurs scripts, leurs bibliothèques de modèles et leurs pages propres au web n'ont pas été étudiés.

| Dépôt | Licence | Sa force | Sa limite | Ce que MDE en tire |
| --- | --- | --- | --- | --- |
| [hculap/skill-motion-graphic](https://github.com/hculap/skill-motion-graphic) | MIT | critique notée avec règle d'arrêt, temps pur | un seul genre | les sept notes et l'arrêt, `critique.md` |
| [mattypark/Motion-graphics-skill](https://github.com/mattypark/Motion-graphics-skill) | aucune | fichier de reprise, voix d'abord | 54 Ko dans un seul fichier | des principes seulement, réécrits : `REPRISE.md`, ordre du son |
| [iart-ai/motion-design-skills](https://github.com/iart-ai/motion-design-skills) | MIT | un langage de mouvement par film | beaucoup de pages proches | la phrase du mouvement, durées et distance, `animation.md` |
| [iamsaipreetham/motion-design-skills](https://github.com/iamsaipreetham/motion-design-skills) | MIT | cinq recettes précises, tableau des défauts | les mêmes blocs répétés cinq fois | `recettes.md`, `volume.md`, `defauts.md` |
| [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) | MIT | refus du générique, comparaison à des pairs | sites web seulement | `dessin.md`, le moment fort tiré d'un fait, la chose qui voyage, les tics d'écriture. Installé pour le web |
| [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | Apache-2.0 | sept pistes hors du cliché, plus fort sans plus d'effets | sites web seulement | `direction.md`, essais rapides et « plus fort » dans `critique.md`. Installé pour le web |

### Comparaison

| Sujet | Commun aux dépôts | Contradiction | MDE avant | MDE maintenant |
| --- | --- | --- | --- | --- |
| Direction | refuser le générique | styles prêts contre style tiré du sujet | déjà fort | le sujet décide ; une façon de bouger s'ajoute |
| Récit | une idée par plan | | déjà fort | la fiche d'une scène |
| Animation | courbes, décalage, anticipation | rebond libre contre rebond interdit | presque rien de chiffré | `animation.md` ; le ressort pour un seul objet |
| 3D | lumière en trois points, ombre de contact | | caméra seulement | `scene-3d.md`, `volume.md`, `monde-3d` |
| Son | voix d'abord, montée puis coup | −14 contre −16 LUFS | une ligne | `son.md` ; entre −16 et −14 |
| Défauts | tableau « on voit, cause, correction » | | dispersé | `defauts.md` |
| Critique | revoir les images plusieurs fois | notes contre absence de note | cinq questions | notes pour choisir quoi corriger, jamais comme preuve |
| Reprise | fichier d'état | journal qui grossit contre fichier réécrit | absente | `REPRISE.md`, réécrit, vingt lignes |

## Extensions installées dans Claude Code

`impeccable@impeccable` 4.13.21 et `taste-skill@taste-skill` 2.6.0, pour l'utilisateur, par la place de marché. Une seule voie d'installation, donc pas de doublon. Elles servent aux **pages web** ; les films suivent `mde`.

À savoir : les deux posent des crochets qui se lancent pendant le travail, et Impeccable télécharge son moteur dans `%USERPROFILE%\.impeccable`. `.agents/skills/impeccable` reste la copie que lisent les autres agents ; Claude Code ne la lit pas.

## Ce qui a changé le 28 décembre 2026

- Sept pages nouvelles : `animation`, `dessin`, `son`, `volume`, `recettes`, `defauts`, `scene-3d`.
- Récit, direction et critique complétés : moment fort tiré d'un fait, tics d'écriture, sept pistes, essais sans mots et sans son.
- Cinq petits skills du logiciel réunis en un seul, `logiciel-motion-studio`, avec toutes leurs règles.
- Deux composants réglés en JSON, tirés du film « Dark in Nubia » : `photo-eclairee` et `signes-graves`.
- Une leçon mesurée : `shader-rapide-et-propre`.
- Montagnes refaites dans `monde-3d` : les hauts sommets poussaient au mauvais endroit.

| Mesure | Avant | Après |
| --- | --- | --- |
| Skills au registre | 7 | 3 |
| Lu d'office au début d'un film (guide, hors goûts), en caractères | 8 598 | 8 952 dans le paquet |
| Pages à la demande | 13, 45 389 caractères | 20, 72 873 caractères |
| Temps par image 3D, huit lieux et les plans | 100 | 49 à 92 dans la page, 10 à 44 avec `scene-3d`, voir [moteur-3d.md](moteur-3d.md) |

## Ce qui n'est pas prouvé

- Aucun film entier n'a encore été fait par une IA faible avec ces nouvelles pages. L'effet sur la qualité reste donc une attente, pas un résultat.
- `photo-eclairee` et `signes-graves` ont été regardés dans un film d'essai de vingt secondes, pas dans un film livré : ils restent en essai.
- Une fiche de départ améliorée n'est pas mise à jour chez une personne qui l'a déjà : seules les fiches nouvelles arrivent.

## Prochaines améliorations

1. L'épreuve qui compte : le même sujet donné à une IA faible, avec l'ancien et le nouveau guide (`scripts/agent-bench.mjs`), regardé sans savoir lequel est lequel.
2. Musique et ambiances calculées par MDE, à partir des sons du film « Dark in Nubia ».
3. Mettre à jour les fiches de départ que la personne n'a pas modifiées.
