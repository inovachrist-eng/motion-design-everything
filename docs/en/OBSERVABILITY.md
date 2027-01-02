# Observability & Monitoring: Motion Studio

## 1. Resource Budget of the Monitoring
The Rust collector (`crates/ms-metrics`) must use **< 1.5% CPU** and **< 25 MB RAM** at rest.

## 2. Metrics Collected
- **Windows system** (`sysinfo` + Win32 PDH through `windows-rs`):
  - Total/available RAM, RAM of `MotionStudio.exe` and of each Worker/Chromium.
  - CPU overall and per process, threads, disk I/O, disk space, network throughput/errors, active connections.
  - GPU / VRAM / Temperature: `nvml-wrapper` (NVIDIA, optional dynamic loading) + PDH `GPU Engine` / DXGI as a graceful fallback.
- **Application**: startup time, API latency per endpoint, duration of MCP calls, SQLite time, DB size, job queue, render duration, effective FPS, cache hit/miss, success rate, size of the MP4s.
- **AI (honest)**: MCP calls, bytes returned, retries, corrections, duration; input/output tokens and cost **only when provided by the model's API**. To reduce wasted retries and repeated read payloads, `harnais.rs` deduplicates identical validation errors (`(xN)`), caps fault reports at 2,400 characters, and breaks stuck auto-retry loops on matching normalized fault signatures (`derniere_faute`), while `service.rs` (`dedupe_repeated_reads`) elides older duplicate results (> 300 chars) of identical read-only tool calls before hard context truncation.

## 3. Retention, Rotation & Correlation
- Each measurement is correlated with `(workspace_id, project_id, video_id, version_id, render_id, job_id, session_id)`.
- 1 s ring buffer in memory (15 min) → raw SQLite (24 h) → 1 min aggregate (7 d) → 1 h aggregate (90 d).
- Structured JSONL logs (`tracing-appender`) with daily rotation and a disk cap (50 MB).

## 4. Comparative Analysis & Optimisation Assistant
- Automatic comparison of `V(n-1)` vs `V(n)` and before/after optimisation (peak RAM, render duration, file size, MCP calls).
- Generation of structured recommendations: **problem**, **supporting measurements**, **severity**, **probable cause**, **proposed solution**, **estimated gain**, **risk of regression**, **result after applying it**.

## 5. Live activity
Each tool call by the AI becomes a row of `ai_activity`, sent to the window with the current scene. Nothing leaves the computer.

## 6. Atelier
Each item keeps its `journal.jsonl`: creation, versions, uses per project, good and bad results, archiving. At startup, one `start:` line per step (folders, database, films, atelier) gives the milliseconds elapsed: a slow start says by itself where it waited. An unreadable starter atelier is reported in the program's journal, without preventing it from starting.

## 7. The journal of each session
One text file per opening of the program, in `<data>/journaux/` (Windows: `%LOCALAPPDATA%\MotionStudio\journaux`).

- **Name**: `[2026-12-29 07h12m19][2026-12-29 07h13m53].txt`, opening then closing. Windows forbids ":" in a name. During the session, the second date is `en cours` (in progress). After a power cut or crash, the next startup completes the name and writes "ARRÊT NON PRÉVU" (unexpected stop).
- **Inside**: version, processor, memory, graphics card; startup steps in milliseconds; load recorded; each render (frames, milliseconds per frame, size, memory); errors; summary, with the requests to the program (count, avg, P95, P99, max since 0.7.6) and the AI's tools counted.
- **3D render telemetry (0.7.6)**: `ms-scene` records per-frame timings (`avg_ms`, `p50_ms`, `p95_ms`, `p99_ms`, `max_ms`) and writes `<output>.metrics.json` alongside rendered video files.
- **Never inside**: title or text of a film, name of a personal folder, account name, key, email address.
- The last 200 are kept. Nothing leaves the computer.

## 8. Session Folders, Hierarchical Flame Graphs & Live Profiling
Each run also writes `<data>/logs/<stamp>__RUNNING/` (`session.json`, `log.txt`, `flamegraph.folded`, `.lock`), renamed to `<open>__<close>` on clean exit or `<open>__CRASHED` on next startup if the lock PID is gone.

- **Exclusive hierarchical stacks (`crates/ms-runtime/src/diary.rs`)**: `SpanTiming` subtracts child span durations from parent spans on close, producing `inferno`-compatible `parent;child;leaf <exclusive_us>` stacks without double counting.
- **App vs System scope (`FoldedScope`)**: `crates/ms-metrics/src/profiling.rs` filters stacks by `app`, `system` (`winit`, `eframe`, `egui`, `wgpu_hal`, etc.), or `all`. Exposed on `GET /api/sessions/{id}/folded?scope=app|system|all`, `GET /api/sessions/{id}/ai-pack?scope=...`, and the **Sessions & Profiling** window page.
- **Structured `log.txt` fields**: `mesure:` events (`première image`, `petites images`, `video`) and other logs preserve `key=value` fields (`duration_ms`, `width`, `height`, `count`, `avg_ms_per_thumb`, `frames_rendered`, `output_bytes`, `backend`, etc.) instead of dropping numeric fields.
- **Enriched `session.json` (backwards-compatible `#[serde(default)]`)**: adds `adapter_name`, `device_type`, `ram_peak_mb`, `ram_available_end_mb`, `redraw_count`, `video_exports_count`, `slow_sql_count`, and (in 0.7.7) `frame_p50_ms`, `frame_p95_ms`, `frame_p99_ms`, `frames_measured`, and `gpu_vram_peak_mb`; `ms-app` reports the selected `wgpu` adapter backend/name/type and redraw count through `ms_app::set_session_observers`.
- **Frame-time percentiles & VRAM peak (`crates/ms-metrics/src/sessions.rs`, `vram.rs`)**: `compute_frame_percentiles(samples_ms)` filters non-finite and negative values, sorts the remaining samples, and computes `(p50, p95, p99)` via linear interpolation (`PERCENTILE.INC`). `ActiveSession::record_frame_ms` stores samples in a bounded ring buffer (4,096 samples, ~32 KB) wired from `ms_app::frame_ui` in `crates/ms-runtime/src/diary.rs`, `vram::probe_used_vram_mb()` performs a best-effort, panic-free `nvidia-smi` probe (500 ms timeout, `CREATE_NO_WINDOW` on Windows, cached `None` when unavailable, summing valid multi-GPU readings via `parse_nvidia_smi_used_mb`), `ActiveSession::record_gpu_vram_mb` tracks peak VRAM, and `flush()` / `close()` / `build_ai_pack_scoped()` persist and include them when present.
- **Live `RUNNING` view**: `diary::follow` samples RAM and best-effort GPU VRAM (via `spawn_blocking`) and flushes every 2 seconds while running, and the **Sessions & Profiling** page auto-refreshes every 2 seconds with 4 base summary cards (plus optional P50/P95/P99 frame-time and peak VRAM cards when present) and an explicit waiting state when data is not yet available.
- **Hotspots, Log Diagnostics & Enriched SVG Flame Graphs (0.7.8)**:
  - `GET /sessions/{id}/hotspots?scope=all|app|system` returns `HotspotReport` (flattened alongside `meta: SessionMeta`): per-function `self_us`/`self_pct`, `inclusive_us`/`inclusive_pct`, `stack_count`, `max_depth`, `top_callers`, `severity` (`critical` ≥20%, `high` ≥10%, `moderate` ≥3%, `low` <3%), `bottleneck_count`, and `subsystems` cost breakdown.
  - `GET /sessions/{id}/diagnostics` returns `{ meta, diagnostics }` (`LogDiagnostics`): level counts (`total_lines`, `error_count`, `warn_count`, `info_count`, `panic_count`, `slow_op_count`), top 25 redacted/normalized repeated `ERROR`/`WARN`/`PANIC` signatures, top 20 slowest duration-bearing log operations, and up to 15 unique redacted resource highlights (`rss`, `ram`, `vram`, `cpu`, `fps`, `memory`, `peak`).
  - `render_flamegraph_svg` adds a header summary line (total ms, #1 hotspot `self %`, top subsystem) and rich per-bar `<title>` tooltips (function, category, inclusive ms/%, self ms/%, depth, and full stack), while `build_ai_pack_scoped` adds Markdown sections for Top Resource-Hungry Functions, Subsystem Resource Breakdown, and Log Diagnostics.
  - `PageSessions` (`crates/ms-app/src/sessions.rs`) caches per-session/scope reports and adds a Resource & Bottleneck KPI strip, sortable Hotspots table with `Top callers` hover tooltips, horizontal Subsystem breakdown bars, and a Log Diagnostics panel with grouped signatures, slowest operations, resource highlights, and a searchable raw log viewer.
