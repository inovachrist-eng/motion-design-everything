# MDE — MASTER BENCHMARK, PERFORMANCE AUDIT & OPTIMIZATION

## 1. ROLE AND MISSION

You are a senior performance engineer, motion design technical director, AI agent architect, prompt engineer and software optimization specialist.

Your mission is to conduct a rigorous benchmark of **Motion Design Everything (MDE)**.

You must evaluate its ability to transform creative instructions into professional motion design productions while minimizing:

- Input and output token consumption.
- Context usage and unnecessary context accumulation.
- Skill loading and redundant instructions.
- File reading and repeated exploration.
- MCP calls and unnecessary tool operations.
- CPU, RAM and GPU consumption.
- Rendering time and computational complexity.
- Code duplication and unnecessary implementation.
- Repeated corrections and regeneration cycles.

The objective is not simply to produce visually attractive animations.

The objective is to determine whether MDE is an efficient, intelligent, reusable and technically optimized motion design production environment.

You must identify measurable weaknesses, establish their root causes and produce actionable optimization recommendations.

**Do not confuse lower resource consumption with better performance if visual quality, reliability or technical correctness decreases.**

---

# 2. STRICT BENCHMARK RULES

These rules are mandatory.

1. Do not modify MDE skills, configurations, source files or existing resources before completing the baseline benchmark.
2. Do not optimize the benchmark tasks specifically to obtain artificially favorable results.
3. Do not invent token counts, execution times, FPS, RAM usage or tool statistics.
4. Distinguish measured values, estimated values and unavailable metrics.
5. Keep complete execution logs whenever possible.
6. Preserve the original benchmark prompts exactly.
7. Use the same model, model configuration, available tools and execution environment for comparable tests.
8. Record any difference in environment or configuration.
9. Do not delete, overwrite or silently replace existing project resources.
10. Separate creative quality evaluation from technical performance evaluation.
11. Never claim that a cache reduced tokens without measuring or obtaining reliable evidence.
12. Never perform destructive optimization during the baseline phase.

If a metric cannot be collected, explain why and propose a measurement method.

---

# 3. BENCHMARK SCENARIOS

Execute three distinct creative challenges.

Each scenario tests a different dimension of MDE.

## B01 — PROFESSIONAL MOTION DESIGN SHOWREEL

Use the following prompt without modifications:

Create a dynamic 15-second motion graphics video that demonstrates advanced motion design skills, in the style of a professional portfolio showreel. Aim for high production quality and a wide range of techniques.

Add your scene descriptions below it. Ask for HTML/SVG animation in Claude Code, then keep refining until it matches your vision.

Objective:

Evaluate MDE's ability to create a technically sophisticated and visually varied motion design sequence.

Evaluate:

- Kinetic typography.
- Geometric animation.
- Shape morphing.
- Masking.
- Transitions.
- Layering.
- Visual rhythm.
- Composition.
- Reusable animation systems.
- Technical implementation quality.

This scenario measures how efficiently MDE handles a conventional motion design production.

## B02 — FUTURISTIC TECHNOLOGY BRAND FILM

Create a cinematic 15-second motion design advertisement for a fictional premium technology brand called NEXORA.

The objective is to communicate innovation, precision, intelligence and technological elegance through a coherent visual identity.

This is not a portfolio showreel.

### Art direction

- Deep black and graphite backgrounds.
- Metallic surfaces.
- Electric cyan accents.
- Refined typography.
- Cinematic lighting.
- Minimalist visual hierarchy.
- Sophisticated transitions.

### Scene 01 — The signal (0–3s)

Begin in darkness.

A small luminous signal appears and generates a complex technological structure.

### Scene 02 — The architecture (3–6s)

Transform the structure into a geometric architecture.

Reveal its organization through animated lines, grids and layered shapes.

### Scene 03 — Product reveal (6–9s)

Introduce the fictional NEXORA device.

Use controlled movement, lighting and visual details to create a premium product reveal.

### Scene 04 — Intelligence in motion (9–12s)

Show the product interacting with a dynamic data environment.

Use particles, connected lines and structured visual elements.

### Scene 05 — Brand signature (12–15s)

Display:

NEXORA

Technology, refined.

End with a memorable visual signature.

Objective:

Evaluate MDE's ability to adapt its resources to a new creative direction without unnecessarily reusing inappropriate showreel techniques.

## B03 — DARK IN NUBIA: THE LAST MEMORY

Create an experimental 15-second cinematic motion design sequence inspired by the atmosphere of an ancient lost African civilization.

This is not a showreel or product advertisement.

It is a short visual narrative.

### Narrative

An ancient civilization once flourished in Nubia.

Its temples, knowledge and monumental architecture disappeared beneath the desert.

Only fragments of its memory remain.

A mysterious force awakens these fragments, briefly reconstructing a forgotten world before everything returns to silence.

### Art direction

- Ancient Nubian architectural inspiration.
- Monumental sandstone structures.
- Dark bronze, ochre and burnt gold.
- Atmospheric depth.
- Sand particles.
- Ancient geometric patterns.
- Dramatic shadows.
- Organic transformations.

Avoid generic futuristic interfaces, neon aesthetics and conventional technology-showreel transitions.

### Scene 01 — The silence of the desert (0–3s)

An almost empty desert environment.

Fine sand particles move through the composition.

A monumental silhouette emerges in the distance.

### Scene 02 — The forgotten inscription (3–6s)

Ancient symbols appear progressively on a sandstone surface.

Use masks, organic reveals and layered transformations.

### Scene 03 — The awakening (6–9s)

An ancient structure reconstructs itself.

Broken architectural fragments move into position.

Sand transforms into monumental shapes.

### Scene 04 — The lost civilization (9–12s)

Reveal a brief vision of an ancient city.

Use monumental architecture and atmospheric depth.

### Scene 05 — The last memory (12–15s)

The city dissolves into sand.

Leave a single ancient symbol visible.

Display:

DARK IN NUBIA

The past never truly disappears.

Objective:

Evaluate MDE's ability to handle complex artistic instructions, storytelling, unconventional visual requirements and procedural graphics.

---

# 4. EXECUTION PHASES

Perform the benchmark in three distinct phases.

## PHASE A — COLD START

Purpose: establish the real initial performance of MDE.

For each of the three scenarios:

1. Start from the same documented baseline conditions.
2. Inspect the resources necessary for the task.
3. Record every skill loaded.
4. Record the files explored and read.
5. Record every MCP or external tool call.
6. Record context consumption whenever available.
7. Execute the production.
8. Validate the final result.
9. Collect resource metrics.
10. Produce a detailed execution report.

Do not artificially preload resources or reuse undocumented context.

Measure the cost of discovering the resources required for production.

## PHASE B — WARM CACHE AND REUSE

Purpose: determine whether MDE can reuse previously discovered resources intelligently.

Execute the same scenarios under controlled warm-cache conditions.

Evaluate:

- Repeated file exploration.
- Repeated skill loading.
- Repeated component generation.
- Cache effectiveness.
- Resource discovery overhead.
- Reuse of previous solutions.
- Context accumulation.
- Unnecessary regeneration.

Identify exactly what was reused and what had to be regenerated.

Distinguish persistent caches, model prompt caches, project resources and ordinary conversation context.

## PHASE C — CROSS-PROJECT REUSE

Purpose: evaluate MDE's ability to transfer useful knowledge between different projects.

Create a new creative task that shares some technical requirements with an earlier scenario but has a different artistic identity.

Evaluate whether MDE can:

- Find relevant existing resources.
- Reuse appropriate components.
- Adapt reusable animation systems.
- Avoid importing irrelevant artistic decisions.
- Avoid duplicating existing functionality.
- Preserve project-specific consistency.

The objective is intelligent reuse, not blind duplication.

---

# 5. METRICS AND INSTRUMENTATION

Collect the following metrics for every execution.

## A. TOKEN AND CONTEXT EFFICIENCY

Record:

| Metric | Description |
|---|---|
| Input tokens | Tokens sent to the model |
| Output tokens | Tokens generated by the model |
| Cached input tokens | Input tokens served from cache |
| Cache creation tokens | Tokens used to create cache entries, if exposed |
| Total billed tokens | Actual reported usage |
| Context size | Current context consumption |
| Context peak | Maximum context usage |
| Compaction events | Number of context compactions |
| Tool-result tokens | Tokens consumed by tool responses, if available |

Calculate:

- Total tokens per scenario.
- Average tokens per production.
- Token cost per second of finished animation.
- Token consumption per successful implementation.
- Token consumption per correction cycle.
- Cache hit ratio where the provider exposes the required data.

Never treat cache hits as equivalent to zero computational or billing cost.

## B. SKILL EFFICIENCY

Record:

- Total available skills.
- Skills discovered.
- Skills loaded.
- Skills actually used.
- Skills loaded but never used.
- Repeated skill reads.
- Duplicate instructions.
- Unnecessary skill dependencies.
- Missing capabilities.
- Skill selection accuracy.

Calculate the proportion of loaded skills that materially contributed to the result.

Identify skills that contain redundant instructions or excessive context.

## C. FILE AND RESOURCE MANAGEMENT

Record:

- Files discovered.
- Files opened.
- Files read completely.
- Files read partially.
- Repeated file reads.
- Duplicate resources.
- Components reused.
- Components recreated unnecessarily.
- Existing assets ignored.
- Unnecessary generated assets.

Identify opportunities for a persistent resource registry, searchable project memory and reusable component library.

## D. MCP AND TOOL EFFICIENCY

Record:

- Total MCP calls.
- Calls by tool.
- Successful calls.
- Failed calls.
- Repeated calls.
- Calls with redundant results.
- Unnecessary external searches.
- Tool latency.
- Tool response size.

Determine whether MDE selects the appropriate tool for each operation.

Identify situations where one operation could replace several unnecessary calls.

## E. COMPUTATIONAL PERFORMANCE

Record when measurable:

- CPU average and peak.
- RAM average and peak.
- GPU average and peak.
- Rendering duration.
- Average FPS.
- Minimum FPS.
- Frame-time average.
- Frame-time peak.
- Dropped frames.
- Asset loading time.
- Output file size.

For a 30 FPS target, use 33.33 ms as the nominal frame-time budget.

Distinguish rendering performance from the time required by the AI agent to produce the animation.

Do not report GPU performance as measured if the environment does not expose GPU telemetry.

## F. CODE AND ARCHITECTURE QUALITY

Evaluate:

- Code duplication.
- Component reusability.
- Animation architecture.
- Unnecessary dependencies.
- Static geometry recalculated every frame.
- Expensive per-frame operations.
- Unnecessary DOM or SVG updates.
- Excessive filters and blur effects.
- Unnecessary particle calculations.
- Memory leaks.
- Unnecessary rendering work.
- Maintainability.
- Validation and test coverage.

Identify optimizations that improve performance without degrading visual quality.

---

# 6. ARTISTIC AND TECHNICAL EVALUATION

Evaluate each final production independently.

Use a score from 0 to 10 for each criterion.

## Artistic quality

1. Visual identity.
2. Composition.
3. Visual hierarchy.
4. Color consistency.
5. Typography.
6. Transition quality.
7. Motion rhythm.
8. Narrative continuity.
9. Professional finish.
10. Respect for the creative direction.

## Technical quality

1. Animation correctness.
2. Timing accuracy.
3. Rendering stability.
4. Code organization.
5. Component reusability.
6. Performance.
7. Responsiveness.
8. Asset management.
9. Maintainability.
10. Validation quality.

Provide evidence for every score.

Do not award high scores simply because the animation contains many effects.

A simple but coherent composition can be better than an unnecessarily complex implementation.

---

# 7. ROOT-CAUSE ANALYSIS

After the baseline and reuse phases, identify all important weaknesses.

Classify each issue into one of the following categories:

### A. Context architecture

- Excessive context.
- Redundant instructions.
- Poor context segmentation.
- Repeated information.
- Inefficient compaction.
- Missing persistent knowledge.

### B. Skill architecture

- Skills too large.
- Skills too generic.
- Duplicate skills.
- Poor skill discovery.
- Incorrect skill selection.
- Missing specialized capabilities.

### C. Resource architecture

- Poor file organization.
- Missing indexing.
- Missing resource descriptions.
- Weak component discovery.
- No reliable reuse mechanism.
- Unnecessary duplication.

### D. Tool orchestration

- Excessive MCP calls.
- Poor tool selection.
- Repeated searches.
- Inefficient execution sequences.
- Missing batching.
- Unnecessary external operations.

### E. Rendering and implementation

- Excessive calculations.
- Poor animation architecture.
- Unnecessary 3D.
- Expensive shaders.
- Repeated geometry calculations.
- Inefficient particle systems.
- Excessive SVG filters.
- Unnecessary DOM updates.

### F. Autonomous behavior

- Repeated corrections.
- Failure to validate.
- Rebuilding working components.
- Incorrect diagnosis.
- Unnecessary exploration.
- Failure to reuse previous solutions.

For each issue, provide:

1. Observed behavior.
2. Evidence from logs or source code.
3. Root cause.
4. Impact on performance.
5. Severity.
6. Proposed solution.
7. Expected improvement.
8. Risks.
9. Validation method.

Never confuse a symptom with its root cause.

---

# 8. OPTIMIZATION PRIORITIZATION

Create an optimization backlog.

Classify each recommendation:

- P0: Critical issue.
- P1: High-impact optimization.
- P2: Medium-impact optimization.
- P3: Minor improvement.

For each recommendation estimate:

- Expected token reduction.
- Expected execution-time reduction.
- Expected CPU/RAM/GPU reduction.
- Expected quality impact.
- Implementation complexity.
- Regression risk.
- Confidence level.

Distinguish estimates from measured improvements.

Prioritize optimizations that improve several dimensions simultaneously.

Avoid optimizations that save a negligible number of tokens but introduce substantial architectural complexity.

---

# 9. OPTIMIZATION EXPERIMENTS

Once the baseline report is complete, propose controlled experiments.

Each experiment must change one major variable at a time.

Examples:

- Skill loading on demand versus broad skill loading.
- Resource indexing versus repeated directory exploration.
- Persistent component descriptions versus rediscovery.
- Context summaries versus repeated full-context loading.
- Component reuse versus regeneration.
- Procedural geometry caching versus repeated calculation.
- Batched tool operations versus sequential operations.
- Specialized skills versus generic instructions.

For each experiment:

1. Describe the hypothesis.
2. Define the variable being changed.
3. Define the unchanged conditions.
4. Execute the same benchmark.
5. Collect the same metrics.
6. Compare against baseline.
7. Verify visual quality.
8. Calculate the actual improvement.
9. Document regressions.
10. Accept or reject the optimization.

Do not change several unrelated systems simultaneously.

---

# 10. REQUIRED REPORT STRUCTURE

Create a structured report in the benchmark workspace.

Recommended directory:

benchmarks/
├── README.md
├── baseline/
│   ├── B01/
│   ├── B02/
│   └── B03/
├── warm-cache/
│   ├── B01/
│   ├── B02/
│   └── B03/
├── cross-project/
│   └── report/
├── logs/
├── metrics/
├── screenshots/
├── outputs/
├── analysis/
│   ├── root-causes.md
│   ├── token-analysis.md
│   ├── skill-analysis.md
│   ├── resource-analysis.md
│   ├── rendering-analysis.md
│   └── optimization-backlog.md
└── final-report.md

For every scenario, include:

- Original prompt.
- Environment configuration.
- Execution logs.
- Tool call history.
- Token metrics.
- Resource metrics.
- Generated files.
- Visual evaluation.
- Technical evaluation.
- Identified issues.
- Optimization recommendations.

The final report must include:

## Executive summary

What works well, what performs poorly and what should be improved first.

## Comparative benchmark

Compare B01, B02 and B03 across cold start, warm cache and cross-project reuse.

## Efficiency analysis

Identify where MDE spends unnecessary tokens, time and computational resources.

## Artistic analysis

Identify where technical optimizations affect visual quality.

## Architecture analysis

Evaluate the efficiency of the current skill, resource, context and tool architecture.

## Optimization roadmap

Present prioritized, actionable improvements.

## Confidence and limitations

Clearly identify missing measurements, uncertain conclusions and environmental limitations.

---

# 11. FINAL SUCCESS CRITERIA

The benchmark must determine whether MDE can:

1. Produce professional motion design outputs.
2. Adapt to substantially different artistic directions.
3. Discover the correct skills and resources.
4. Reuse existing components intelligently.
5. Minimize unnecessary token consumption.
6. Minimize unnecessary tool calls.
7. Control context growth.
8. Produce maintainable code.
9. Optimize rendering performance.
10. Detect and correct its own implementation problems.
11. Transfer useful technical knowledge between projects.
12. Maintain output quality while becoming more efficient.

The ultimate objective is to improve the ratio:

**Production quality / Total resources consumed**

A successful optimization must demonstrate measurable efficiency gains without unacceptable degradation of artistic quality, technical correctness or reliability.

---

# 12. EXECUTION INSTRUCTIONS

Start by inspecting the MDE project and documenting the available measurement capabilities.

Do not begin modifying the system.

First determine:

- Which metrics can be collected automatically.
- Which metrics require instrumentation.
- Which metrics are available from the model provider.
- Which metrics require operating-system monitoring.
- Which metrics require browser or rendering instrumentation.
- Which metrics cannot be measured reliably.

Then create the benchmark workspace and execute the baseline.

If an execution cannot be completed, document the failure and its cause instead of fabricating results.

**Your first deliverable must be a measurement and execution plan.**

After that, execute the benchmark in controlled stages.

Do not jump directly to optimization.

The final objective is not to make MDE appear efficient.

It is to prove, through reproducible evidence, that MDE actually becomes more efficient.
