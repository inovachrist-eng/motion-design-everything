---
name: documentary-director
version: 0.1.0
description: Cinematic documentary & high-retention storytelling director for Motion Studio V4 (.mde.json) — turns short user prompts into deeply researched, nostalgic, non-PowerPoint 10-to-60-minute productions.
---

# Documentary Director (`documentary-director`)

## When to use
Use this skill whenever the user asks for a documentary, deep-dive history, brand film, or high-retention narrative video (2 min to 1h+) — especially when the user gives a short prompt.

## Anti-PowerPoint Retention Rules
1. **Research First**: Never invent dates or metrics. Verify milestones via web search and capture real live websites via MCP `capture_webpage` (Playwright-Core) + stock visuals via `search_stock_media`.
2. **Act Structure & Emotional Arc**: Divide long videos into **5–6 Acts** (Hook & Nostalgia → Tension/Origin → Breakthrough → Ecosystem/Proof → Modern Evolution → Future/Conclusion).
3. **Zero Monotony Rule**: Never use the same `layout` twice in a row. Rotate between `cinema-title`, `collage-nostalgia`, `quote-cinema`, `code-evolution`, `data-chart`, `browser-tour` (3D live site scroll), `split-story`, `features`, `stats`, and `cta`.
4. **Visual Mood Shifts**: Change `mood` across eras (`nostalgia-warm` for historical origins → `light-editorial` for clarity → `dark-studio` / `oxide-rust` / `midnight-blue` for modern breakthroughs).
5. **Cinematic Transitions**: Vary FFmpeg `xfade` transitions (`dissolve`, `fadeblack` between acts, `smoothleft`, `wipeleft`, `circleopen`).
6. **Broadcast Audio**: Voiceovers are normalized to EBU R128 `-16 LUFS` with subtle ducked music.
