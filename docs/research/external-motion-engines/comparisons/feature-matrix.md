# Matrice des fonctionnalités — Dépôts externes vs MDE v5

| Fonctionnalité | MDE v5 (avant) | MotionForge | Genmotion | givemotion | Motion Anything | Lumina | ft-motion | MotionCraft | Motion Lab | HyperFrames |
|---|---|---|---|---|---|---|---|---|---|---|
| Format déclaratif JSON / IR | ✅ 3-file DI `.mde.json` | ⚠️ Multi-moteurs | ✅ Creative IR | ✅ Blocs HTML | ✅ JSON/Recettes | ❌ UI GPU | ⚠️ Brief JS | ⚠️ Remotion | ⚠️ 3 pipelines | ✅ HTML/GSAP |
| Rendu déterministe `f(t)` | ✅ `window.seekTo(t)` | ⚠️ Selon moteur | ✅ Workers Skia | ✅ Segments | ⚠️ Export mixte | ✅ 120Hz UI | ✅ Pur `f(t)` | ✅ Remotion | ✅ Remotion | ✅ `__timelines` |
| Physique ressort & OKLab | ⚠️ Easing GSAP | ❌ | ✅ Natif | ❌ | ⚠️ CSS/JSON | ❌ | ⚠️ Subframes | ❌ | ❌ | ⚠️ GSAP |
| Bruit déterministe seedé | ❌ Utilitaire dédié | ❌ | ⚠️ | ❌ | ❌ | ❌ | ✅ Pur `f(t)` | ❌ | ❌ | ❌ |
| Planche-contact (`contact-sheet`) | ⚠️ PNG isolés | ✅ `contact_sheet.py` | ⚠️ | ✅ `snapshot` | ❌ | ❌ | ✅ `sheet.png` | ⚠️ | ❌ | ⚠️ |
| Garde-fou densité texte | ❌ | ✅ `textcheck.mjs` | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| `llms.txt` racine | ❌ | ❌ | ❌ | ✅ Concis | ❌ | ❌ | ❌ | ❌ | ❌ | ⚠️ Manifest |
| Skills modulaires (`references/`) | ⚠️ 14 plats | ❌ | ✅ `skills/` | ✅ `skills/` | ⚠️ Packs | ❌ | ⚠️ Brief | ✅ `skills/` | ✅ Audits | ✅ `references/` |
| Serveur MCP intégré | ✅ Complet (30+ outils) | ❌ | ✅ `src/mcp.ts` | ❌ | ⚠️ Multi-agent | ❌ | ❌ | ❌ | ❌ | ⚠️ |
| Sync voix + `xfade` auto-align | ⚠️ Tail concats | ⚠️ `word_timings` | ❌ | ❌ | ❌ | ❌ | ⚠️ `-14 LUFS` | ✅ Word-timed | ⚠️ Audit FFmpeg | ⚠️ |
| 3D / Shiki / Brand Icons | ✅ Intégré | ⚠️ Three.js | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ⚠️ |

> **Légende** : `✅` Présent / vérifié · `⚠️` Partiel ou dépendant du mode · `❌` Absent du dépôt vérifié.
