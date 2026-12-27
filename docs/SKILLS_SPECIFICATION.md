# Skills de MDE

## Où ils sont

Le contenu est dans `skills/`. Le registre `skills/registry.json` donne la liste, lue aussi par le MCP (`list_skills`, `get_skill`).

| Skill | Rôle |
| --- | --- |
| `mde` | Faire un film, de l'idée au MP4. Le seul skill à utiliser pour cela |
| `artistique-sdk` | Ancien format de scènes, encore utile au code et aux sites |
| `project-analysis`, `component-intelligence`, `performance-optimization`, `token-efficiency`, `documentation-maintenance` | Concernent le logiciel Motion Studio, pas les films |

## Comment un agent trouve `mde`

| Agent | Porte d'entrée |
| --- | --- |
| Claude Code | `.claude/skills/mde/SKILL.md` |
| Agents qui lisent `.agents/skills` | `.agents/skills/mde/SKILL.md` |
| Client MCP | `get_skill("mde")`, ou la ressource `motion://llms.txt` |
| Autre IA | `llms.txt`, à la racine |

Les deux premiers fichiers sont des pointeurs de quelques lignes vers `skills/mde/SKILL.md`. Ils ne contiennent aucune règle : on ne modifie que l'original. Un test vérifie que leur description reste la même.

`.agents/skills` contient aussi `impeccable` et `media-use`, écrits par d'autres (voir [CREDITS.md](../CREDITS.md)).

## Règles d'écriture

- `SKILL.md` reste court ; le détail va dans `references/`, lu au besoin.
- Les liens sont relatifs, jamais vers un disque. Un test le vérifie.
- Une règle est écrite à un seul endroit.
- `format.md` et `catalog.llm.md` sont générés : `npm run docs:sync`.
