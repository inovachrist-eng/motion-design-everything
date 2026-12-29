# Targeted fixes integrated

| Problem | Root cause | Fix | Status |
|---|---|---|---|
| **Residual audio/video drift on final concat without music** | The `else` branch (final non-beat concat) of `scripts/render-artistique.mjs` applied `aresample=async=1:first_pts=0` without padding or cutting the audio to the exact duration of the concatenated video track. | Probe `probeDurationSec` + `apad=whole_dur=${vDur},atrim=0:${vDur}` and `-t ${vDur}` in the non-beat `else`. | ✅ Implemented |
| **Overload of text not detected** | `validateMdeStrict` did not measure the words/second density of the voiceover per scene. | Non-blocking warning `TEXT_DENSITY_HIGH` when `> 4.5 words/s`. | ✅ Implemented |
| **Scattered visual inspection** | The `--preview-only` PNGs had to be opened one by one. | `scripts/contact-sheet.mjs` + MCP tool `build_contact_sheet`. | ✅ Implemented & verified |
