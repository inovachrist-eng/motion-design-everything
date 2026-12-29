# Feature matrix: External repositories vs MDE v5

| Feature | MDE v5 (before) | MotionForge | Genmotion | givemotion | Motion Anything | Lumina | ft-motion | MotionCraft | Motion Lab | HyperFrames |
|---|---|---|---|---|---|---|---|---|---|---|
| Declarative JSON format / IR | ✅ 3-file DI `.mde.json` | ⚠️ Multi-engine | ✅ Creative IR | ✅ HTML blocks | ✅ JSON/Recipes | ❌ GPU UI | ⚠️ JS brief | ⚠️ Remotion | ⚠️ 3 pipelines | ✅ HTML/GSAP |
| Deterministic render `f(t)` | ✅ `window.seekTo(t)` | ⚠️ Depends on engine | ✅ Skia workers | ✅ Segments | ⚠️ Mixed export | ✅ 120Hz UI | ✅ Pure `f(t)` | ✅ Remotion | ✅ Remotion | ✅ `__timelines` |
| Spring physics & OKLab | ⚠️ GSAP easing | ❌ | ✅ Native | ❌ | ⚠️ CSS/JSON | ❌ | ⚠️ Subframes | ❌ | ❌ | ⚠️ GSAP |
| Seeded deterministic noise | ❌ Dedicated utility | ❌ | ⚠️ | ❌ | ❌ | ❌ | ✅ Pure `f(t)` | ❌ | ❌ | ❌ |
| Contact sheet (`contact-sheet`) | ⚠️ Isolated PNGs | ✅ `contact_sheet.py` | ⚠️ | ✅ `snapshot` | ❌ | ❌ | ✅ `sheet.png` | ⚠️ | ❌ | ⚠️ |
| Text density guardrail | ❌ | ✅ `textcheck.mjs` | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| Root `llms.txt` | ❌ | ❌ | ❌ | ✅ Concise | ❌ | ❌ | ❌ | ❌ | ❌ | ⚠️ Manifest |
| Modular skills (`references/`) | ⚠️ 14 flat | ❌ | ✅ `skills/` | ✅ `skills/` | ⚠️ Packs | ❌ | ⚠️ Brief | ✅ `skills/` | ✅ Audits | ✅ `references/` |
| Built-in MCP server | ✅ Complete (30+ tools) | ❌ | ✅ `src/mcp.ts` | ❌ | ⚠️ Multi-agent | ❌ | ❌ | ❌ | ❌ | ⚠️ |
| Voice sync + `xfade` auto-align | ⚠️ Tail concats | ⚠️ `word_timings` | ❌ | ❌ | ❌ | ❌ | ⚠️ `-14 LUFS` | ✅ Word-timed | ⚠️ FFmpeg audit | ⚠️ |
| 3D / Shiki / Brand Icons | ✅ Integrated | ⚠️ Three.js | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ⚠️ |

> **Legend**: `✅` Present / verified · `⚠️` Partial or dependent on the mode · `❌` Absent from the verified repository.
