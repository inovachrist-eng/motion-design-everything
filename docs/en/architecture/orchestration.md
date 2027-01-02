# Orchestration of the agents

Specific to the branch `moteur/3d-rapide`. Nothing starts without the person's go-ahead.

## Who does what

| Role | Model | Effort | File |
| --- | --- | --- | --- |
| Orchestrator: splits, decides, reviews, merges | Opus 5.6 | extra | the main session |
| `moteur-rust`: the engine and the program | Opus | medium | `.claude/agents/moteur-rust.md` |
| `moteur-web`: drawing in the page, shaders | Opus | medium | `.claude/agents/moteur-web.md` |
| `scenes-3d`: ready-to-use components | Opus | medium | `.claude/agents/scenes-3d.md` |
| `mesure`: runs the bench, returns figures | Opus | low | `.claude/agents/mesure.md` |
| `relecture`: looks for the errors of a change | Opus | low | `.claude/agents/relecture.md` |

## Why this saves tokens

A session pays again, at each message, for everything it has already read. So the orchestrator keeps a short conversation, and each agent starts from a blank page with a brief instruction.

1. **The instruction fits in 15 lines**: goal, files allowed, proof expected. The agent reads the rest itself.
2. **The answer fits in 15 lines**: what changed, the figure before and after, what is left. Long results go in `tmp/agents/<lot>.md`.
3. **The orchestrator does not reread whole files**: it reads the diff and the bench report.
4. **One agent per lot, one lot per agent.** An agent that has finished is replaced, not extended.
5. **Two failures, we stop.** The agent hands back what it knows; the orchestrator changes approach.
6. **No agent for a small job.** Fewer than five commands: the orchestrator does it.

## Rules of the PC

The PC has 8 GB and four threads. A single heavy job at a time: a render, a Rust compilation or a bench. Two agents at most at the same time, on different files. Long measurements go to GitHub Actions.

## How a lot unfolds

```text
orchestrator ──instruction──► agent that writes ──► "mesure" agent ──► report A | B
      ▲                                                                  │
      └── looks at the sheet, merges or sends back once ◄── "relecture" agent
```

## Instruction template

```text
Lot: 3.2, shadows of the temple
Goal: the "temple" scene drawn in triangles with a soft shadow.
Files: benchmarks/moteur-3d/variantes/triangles.mjs only.
Proof: node scripts/bench-3d.mjs --a reference --b triangles --scenes temple
       → 50% faster, SSIM noted, sheet attached.
Do not touch: the portal, the other variants.
Answer in 15 lines at most.
```
