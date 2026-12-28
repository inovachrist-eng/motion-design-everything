# Skills de MDE

Vue d'ensemble, comparaison avec d'autres projets et mesures : [architecture/skills.md](architecture/skills.md).

## Où ils sont

Tout est dans `.agents/skills`. Le registre `.agents/skills/registry.json` donne la liste, lue aussi par le MCP (`list_skills`, `get_skill`).

| Skill | Rôle |
| --- | --- |
| `mde` | Faire un film, de l'idée au MP4. Le seul skill à utiliser pour cela |
| `artistique-sdk` | Ancien format de scènes, encore utile au code et aux sites |
| `logiciel-motion-studio` | Concerne le code du logiciel, pas les films. Réunit cinq anciens petits skills |

Ce que les films apprennent ne va pas dans un skill, mais dans l'atelier (`atelier_*`) : voir `references/atelier.md` du skill `mde`.

Le MCP lit ces moments dans les chapitres de `SKILL.md`, par leur titre. Renommer un chapitre fait échouer `skills-loader.test.ts` : c'est voulu.

Un composant y est rangé avec `reglages.json`, qui décrit chaque réglage : l'IA l'emploie depuis le JSON du film sans lire son code. `references/moteurs.md` donne les commandes et les sons, pour ne pas fouiller le moteur.

Essai de référence : `precis-03`, un film fait avec le MCP seul (`benchmarks/results/precis-v3.json`). Une leçon d'un essai s'ajoute en une ligne à la page concernée, comme celle des foules trop denses dans `film.md`.

## Comment un agent trouve `mde`

| Agent | Porte d'entrée |
| --- | --- |
| Agents qui lisent `.agents/skills` | `.agents/skills/mde/SKILL.md`, le guide lui-même |
| Claude Code | `.claude/skills/mde/SKILL.md`, un renvoi de quelques lignes |
| Client MCP | L'essentiel arrive avec `project_create`, la méthode entière avec `get_skill("mde/methode")` ; sans rien demander, les questions de critique avec `project_preview`, la livraison avec le film fini. Le reste par `get_skill("mde")` ou `get_skill("mde/camera")` |
| Autre IA | `llms.txt`, à la racine |

Claude Code ne lit que `.claude/skills` : le renvoi reste donc nécessaire. Il ne contient aucune règle, et un test vérifie que sa description reste celle de l'original.

`.agents/skills` contient aussi `impeccable` et `media-use`, écrits par d'autres (voir [CREDITS.md](../CREDITS.md)).

## Règles d'écriture

- `references/film.md` suffit pour un film court : composants, JSON, dessin sur mesure, commandes. Les autres pages s'ouvrent pour un besoin précis. L'IA relit tout ce qu'elle a ouvert à chaque étape : une page de trop se paie vingt fois.
- `SKILL.md` reste court ; le détail va dans `references/`, lu au besoin.
- Les liens sont relatifs, jamais vers un disque. Un test le vérifie.
- Une règle est écrite à un seul endroit.
- `format.md` et `catalog.llm.md` sont générés : `npm run docs:sync`.
