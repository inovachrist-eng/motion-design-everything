# Performance & Optimisation Plan: Motion Studio

## 1. Discipline: Measure Before Optimising
Every optimisation follows the cycle: **Measured baseline → Change → New measurement → Diff report**. No risky optimisation is applied without a test and a possible rollback.

## 2. Video Render Profiles

| Profile | Resolution / Scale | FPS | Codec / CRF | Use |
|---|---|---|---|---|
| `draft` | 0.5x (e.g. 960×540) | 24 / 30 | Fast H.264 (`ultrafast`, CRF 28) | AI agent iteration & quick validation |
| `preview` | 0.75x (e.g. 1280×720) | 30 | H.264 (`veryfast`, CRF 23) | Visual review by a human |
| `production` | 1.0x (1920×1080) | 30 / 60 | H.264 (`medium`, CRF 18) | Standard delivery |
| `high_quality` | 1.0x / 4K | 60 | H.264 / ProRes (`slow`, CRF 14) | Final master |

## 3. Verified Render Optimisations
- **Cache per scene (hash)**: `sha256(scene_config + assets_hashes + brandkit_hash + profile)`. Unchanged scenes are not rendered again; Rust drives FFmpeg to concatenate without re-encoding (`-c copy`) when the stream parameters match.
- **Adaptive concurrency**: `ms-worker-host` computes Remotion's `concurrency` from the free RAM and the CPU cores measured by `ms-metrics`.
- **Asset & font cache**: pre-indexing by SHA-256 on the Rust side to avoid repeated reloads in Chromium.
- **Resume & Cancel**: split into `frameRange` segments for long videos + immediate stop through Windows Job Objects.
- **Cut-group `-c copy` planning (`planConcatGroups`)**: consecutive `cut` scenes are grouped into lossless FFmpeg `-c copy` concat batches while preserving exact `xfade` joins at dissolve/transition boundaries (no duplicated scenes).
- **Per-scene resume checkpoints**: `loadRenderCheckpoint`, `saveRenderCheckpoint`, and `clearRenderCheckpoint` persist completed scene MP4s to `CACHE_DIR/checkpoint-<filmKey>.json`, guarding against mismatched `filmKey` or missing/empty MP4s, skipping completed scenes on resume, and clearing the checkpoint once the final output succeeds.

### Measuring memory
`node --experimental-strip-types scripts/bench-mde.mjs --films sdk,<film.mdsl>` gives, for real films, the memory peak, who holds it (browser, FFmpeg, engine) and the time per second of film. `--chrome <path>` compares two browsers.

## 4. AI Token Optimisation
- Compact pre-computed summaries (< 300 tokens per project/video).
- SHA-256 fingerprints to analyse only the files that changed.
- Strict pagination on all MCP endpoints and tools.
- Skills loaded on demand through `.agents/skills/registry.json`.

## Using all the hardware (27 December 2026)

Film `precis-03`, 20 s in 1080p, without cache, on an i5-7300U (2 cores, 4 threads), HD 620, 8 GB, hard disk. One measurement of each.

| | Before | After |
| --- | --- | --- |
| Duration | 125.6 s | **67.8 s** |
| Processor | 56% | 66% |
| Graphics card (drawing) | 10% | 22% |
| Lowest free memory | 2,789 MB | 2,411 MB |
| Size of the film | 28.0 MB | 36.6 MB |

- **Two scenes at a time** on a small PC when 2.5 GB are free at the start, otherwise only one.
- **Compression by the Intel chip** (`h264_qsv`), two notches finer than `libx264`. Against the original frames, the SSIM difference is 0.0005 on average over four frames. NVENC and AMF stay reserved for drafts: their quality has not been compared.
- To go back to the old way: `--concurrency 1 --encoder x264`.
