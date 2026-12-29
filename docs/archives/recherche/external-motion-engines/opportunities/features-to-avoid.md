# Features to avoid

| Feature | Origin | Reason for the rejection |
|---|---|---|
| **Rewrite in native Skia** | `genmotion` | Would lose Tailwind CSS v4, Shiki, Three.js, Playwright and would complicate the Windows/Linux CI. |
| **Replacement of the engine with Rust GPU UI** | `lumina` | Lumina is a UI compositor, not a JSON→MP4 video engine. |
| **Maintaining 3 parallel engines** | `motionforge`, `motion-lab` | Doubles/triples the maintenance and the visual regressions. |
| **Copying code from `motion-lab`** | `motion-lab` | Repository without a licence (`no license`): legal risk. |
| **Mandatory Python dependency (`numpy`/`scipy`/`matplotlib`)** | `ft-motion`, `motionforge` | Makes the local Windows installation heavier; FFmpeg + Node 24 are enough for the contact sheet. |
| **Multi-subframe motion blur active by default** | `ft-motion` | Would multiply the render time by 4–8× on a modest CPU (i5-7300U 2C/4T). |
| **Duplicating 403 unvalidated recipes** | `motion-anything` | Risk of a regression in quality and of inconsistency with `tokens.mde.json`. |
