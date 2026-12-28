# Orchestration des agents

Propre à la branche `moteur/3d-rapide`. Rien ne démarre sans le feu vert de la personne.

## Qui fait quoi

| Rôle | Modèle | Effort | Fichier |
| --- | --- | --- | --- |
| Orchestrateur : découpe, décide, relit, fusionne | Opus 5.6 | extra | la session principale |
| `moteur-rust` : le moteur et le programme | Opus | moyen | `.claude/agents/moteur-rust.md` |
| `moteur-web` : dessin dans la page, shaders | Opus | moyen | `.claude/agents/moteur-web.md` |
| `scenes-3d` : composants prêts à l'emploi | Opus | moyen | `.claude/agents/scenes-3d.md` |
| `mesure` : lance le banc, rend des chiffres | Opus | faible | `.claude/agents/mesure.md` |
| `relecture` : cherche les erreurs d'un changement | Opus | faible | `.claude/agents/relecture.md` |

## Pourquoi cela économise les jetons

Une session paie de nouveau tout ce qu'elle a déjà lu à chaque message. L'orchestrateur garde donc une conversation courte, et chaque agent repart d'une page blanche avec une consigne brève.

1. **La consigne tient en 15 lignes** : but, fichiers autorisés, preuve attendue. L'agent lit le reste lui-même.
2. **La réponse tient en 15 lignes** : ce qui a changé, le chiffre avant et après, ce qui reste. Les longs résultats vont dans `tmp/agents/<lot>.md`.
3. **L'orchestrateur ne relit pas les fichiers entiers** : il lit le diff et le rapport du banc.
4. **Un agent par lot, un lot par agent.** Un agent qui a fini est remplacé, pas rallongé.
5. **Deux échecs, on arrête.** L'agent rend ce qu'il sait ; l'orchestrateur change d'approche.
6. **Pas d'agent pour un petit travail.** Moins de cinq commandes : l'orchestrateur le fait.

## Règles du PC

Le PC a 8 Go et quatre fils. Un seul travail lourd à la fois : un rendu, une compilation Rust ou un banc. Deux agents au plus en même temps, sur des fichiers différents. Les longues mesures vont sur GitHub Actions.

## Le déroulé d'un lot

```text
orchestrateur ──consigne──► agent qui écrit ──► agent « mesure » ──► rapport A | B
      ▲                                                                │
      └──── regarde la planche, fusionne ou renvoie une fois ◄── agent « relecture »
```

## Modèle de consigne

```text
Lot : 3.2, ombres du temple
But : la scène « temple » dessinée en triangles avec une ombre douce.
Fichiers : benchmarks/moteur-3d/variantes/triangles.mjs seulement.
Preuve : node scripts/bench-3d.mjs --a reference --b triangles --scenes temple
         → plus rapide de 50 %, SSIM noté, planche jointe.
Ne touche pas : le portail, les autres variantes.
Réponds en 15 lignes au plus.
```
