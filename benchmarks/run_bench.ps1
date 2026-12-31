# Reproducible runner for the 0.7.6 pure-Rust Carre benchmark (60 s, 1920x1080, 30 fps)
param([switch]$SkipWarm)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
node "$root\benchmarks\bench-compile.mjs"
Remove-Item -Recurse -Force -ErrorAction SilentlyContinue "$root\tmp\bench-cache-new"
node "$root\benchmarks\monitor-run.mjs" --log "$root\benchmarks\logs\new_cold.log" --mem "$root\benchmarks\logs\new_cold_mem.json" --mp4 "$root\benchmarks\new_carre.mp4" --cwd "$root" -- node "$root\benchmarks\carre-new\render-v076.mjs" --spec "$root\benchmarks\carre-new\film.mdsl" --out "$root\benchmarks\new_carre.mp4" --cache-dir "$root\tmp\bench-cache-new" --metrics-out "$root\benchmarks\logs\new_cold_metrics.json"
if (-not $SkipWarm) {
  node "$root\benchmarks\monitor-run.mjs" --log "$root\benchmarks\logs\new_warm.log" --mem "$root\benchmarks\logs\new_warm_mem.json" --mp4 "$root\tmp\new_carre_warm.mp4" --cwd "$root" -- node "$root\benchmarks\carre-new\render-v076.mjs" --spec "$root\benchmarks\carre-new\film.mdsl" --out "$root\tmp\new_carre_warm.mp4" --cache-dir "$root\tmp\bench-cache-new" --metrics-out "$root\benchmarks\logs\new_warm_metrics.json"
  Remove-Item -Force -ErrorAction SilentlyContinue "$root\tmp\new_carre_warm.mp4"
}
node "$root\scripts\audit-mp4.mjs" --mp4 "$root\benchmarks\new_carre.mp4" --deep
