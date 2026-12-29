#!/usr/bin/env node
/**
 * MDE render benchmark. Measures wall time, peak memory of the render process tree,
 * cache size and audio/video drift on two synthetic films (2D and 3D).
 *
 *   node --experimental-strip-types scripts/bench-mde.mjs [--only 2d|3d|latency] [--passes 3] [--out report.json]
 *
 *   … bench-mde.mjs --films sdk,a/film.mdsl,b/film.mdsl [--profile draft] [--chrome <path>] [--out report.json]
 *       Real films, one after the other: peak memory, who holds it, and seconds per second of film.
 *       `sdk` is the synthetic 2D film, made only of the engine's own layouts.
 *
 * Each pass renders a short and a long version of the same film with an empty cache:
 * the difference isolates the cost per frame from the start-up cost.
 * Every render first waits for a quiet machine; the load it saw is kept in the report.
 * Exit code 1 when a budget is missed. Nothing is written outside a temporary folder and --out.
 */
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';
import { filmToMdsl } from '../packages/artistique/src/mdsl.ts';
import { createLivePropSession } from '../packages/artistique/src/live-patch.ts';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const arg = (name, fallback) => {
  const i = process.argv.indexOf(`--${name}`);
  return i >= 0 && process.argv[i + 1] ? process.argv[i + 1] : fallback;
};
const ONLY = arg('only', '');
const PASSES = Math.max(1, Number(arg('passes', '3')));
const OUT = arg('out', '');
const FILMS = arg('films', '').split(',').filter(Boolean);
if (arg('chrome', '')) process.env.CHROME_PATH = path.resolve(arg('chrome', ''));
const PORT = Number(arg('port', '9480'));
const FPS = 24;
const SHORT_SEC = 4;
const LONG_SEC = 10;
const BUDGET = { spreadPct: 15, latencyMs: 5, driftFrames: 1 };
const QUIET = { loadPct: 20, maxWaitSec: 60 };

const median = (xs) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)];
const spreadPct = (xs) => Number((((Math.max(...xs) - Math.min(...xs)) / median(xs)) * 100).toFixed(1));
const round = (n, d = 2) => Number(n.toFixed(d));

function film(kind, totalSec, audioTrack) {
  const sceneSec = totalSec / 2;
  const scene = (i) =>
    kind === '3d'
      ? {
          key: `scene.bench.w${i}`,
          layout: 'spatial-world',
          title: 'Relief',
          content: {
            zones: [{ key: `z${i}`, kind: `bench-${i}`, startSec: 0, endSec: sceneSec, fogHex: '#0E121B', zenithHex: '#080B12', horizonHex: '#1C2436' }],
            cameraWaypoints: [
              { atSec: 0, eye: [0, 260, 1200], target: [0, 260, 0] },
              { atSec: sceneSec, eye: [300, 300, 800], target: [0, 260, -200] },
            ],
            meshes: [{ key: `m${i}`, type: 'portal-arch', position: [0, 0, 0], enterSec: 0 }],
            callouts: [{ key: `c${i}`, position: [0, 320, 0], enterSec: 0, exitSec: sceneSec, headline: '207 %' }],
          },
        }
      : {
          key: `scene.bench.d${i}`,
          layout: 'metaphor-diagram',
          title: 'Boucle',
          content: {
            kind: 'closed-circuit',
            centerMetric: '207 %',
            centerLabel: 'DETTE',
            nodes: ['Prix', 'Achats', 'Marges', 'Salaires'].map((label) => ({ label, sub: 'Exemple' })),
            flows: ['A', 'B', 'C', 'D'],
          },
        };
  return {
    $schema: 'mde/v7',
    schemaVersion: '7.0.0',
    key: `bench.${kind}`,
    title: 'Banc MDE',
    direction: { format: '16:9', fps: FPS, theme: 'light-editorial', hideFooter: true, sfx: false, voiceSource: 'audioTrack', syncMode: 'audioTrack', audioTrack },
    scenes: [0, 1].map((i) => ({
      ...scene(i),
      durationSec: sceneSec,
      transition: i === 0 ? { type: 'cut', duration: 0 } : { type: 'dissolve', duration: 0.4 },
      cues: [{ key: `cue.${i}`, atSec: 0.5, target: 'title', action: 'focus' }],
    })),
  };
}

/** Samples the private memory of a process and all its descendants, every second or two. */
function startMemorySampler(rootPid) {
  const script =
    process.platform === 'win32'
      ? ['powershell', ['-NoProfile', '-NonInteractive', '-Command',
          'while($true){ Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,PrivatePageCount,Name | ForEach-Object { "$($_.ProcessId) $($_.ParentProcessId) $($_.PrivatePageCount) $($_.Name)" }; "--"; Start-Sleep -Milliseconds 1000 }']]
      : ['sh', ['-c', 'while :; do ps -eo pid=,ppid=,rss=,comm= | awk \'{print $1,$2,$3*1024,$4}\'; echo --; sleep 2; done']];
  const child = spawn(script[0], script[1], { stdio: ['ignore', 'pipe', 'ignore'] });
  let buffer = '';
  let peak = 0;
  let who = {};
  let samples = 0;
  child.stdout.on('data', (chunk) => {
    buffer += chunk;
    let cut;
    while ((cut = buffer.search(/--\r?\n/)) >= 0) {
      const rows = buffer.slice(0, cut).trim().split(/\r?\n/).map((l) => { const [pid, ppid, mem, ...name] = l.trim().split(/\s+/); return [Number(pid), Number(ppid), Number(mem), name.join(' ')]; });
      buffer = buffer.slice(buffer.indexOf('\n', cut) + 1);
      const children = new Map();
      const bytes = new Map();
      const names = new Map();
      for (const [pid, ppid, mem, name] of rows) {
        names.set(pid, /chrome|shell/i.test(name) ? 'browser' : /ffmpeg/i.test(name) ? 'ffmpeg' : /node/i.test(name) ? 'engine' : 'other');
        bytes.set(pid, mem);
        children.set(ppid, [...(children.get(ppid) || []), pid]);
      }
      let total = 0;
      const now = {};
      const seen = new Set();
      const stack = [rootPid];
      while (stack.length) {
        const pid = stack.pop();
        if (seen.has(pid)) continue;
        seen.add(pid);
        total += bytes.get(pid) || 0;
        now[names.get(pid)] = (now[names.get(pid)] || 0) + (bytes.get(pid) || 0);
        stack.push(...(children.get(pid) || []));
      }
      if (total > peak) { peak = total; who = now; }
      samples += 1;
    }
  });
  return () => {
    child.kill();
    return { peakMb: Math.round(peak / 1048576), who: Object.fromEntries(Object.entries(who).map(([k, v]) => [k, Math.round(v / 1048576)])), samples };
  };
}

/** Waits until other programs leave the CPU mostly idle. Returns the load seen just before starting. */
async function waitForQuiet() {
  const read = () => os.cpus().reduce((a, c) => {
    const total = Object.values(c.times).reduce((x, y) => x + y, 0);
    return { idle: a.idle + c.times.idle, total: a.total + total };
  }, { idle: 0, total: 0 });
  const t0 = performance.now();
  for (;;) {
    const a = read();
    await new Promise((r) => setTimeout(r, 2000));
    const b = read();
    const loadPct = Math.round(100 * (1 - (b.idle - a.idle) / Math.max(1, b.total - a.total)));
    const waitedSec = Math.round((performance.now() - t0) / 1000);
    if (loadPct <= QUIET.loadPct || waitedSec >= QUIET.maxWaitSec) return { loadPct, waitedSec };
  }
}

function dirMb(dir) {
  return round(fs.readdirSync(dir).reduce((sum, f) => sum + fs.statSync(path.join(dir, f)).size, 0) / 1048576, 1);
}

function streamSec(file, stream) {
  const res = spawnSync('ffprobe', ['-v', 'error', '-select_streams', stream, '-show_entries', 'stream=duration', '-of', 'csv=p=0', file], { encoding: 'utf8' });
  const sec = Number.parseFloat(res.stdout);
  if (!Number.isFinite(sec)) throw new Error(`ffprobe found no ${stream} duration in ${file}`);
  return sec;
}

async function renderOnce(work, kind, totalSec, label) {
  const dir = path.join(work, label);
  fs.mkdirSync(dir, { recursive: true });
  const wav = path.join(dir, 'tone.wav');
  const tone = spawnSync('ffmpeg', ['-y', '-v', 'error', '-f', 'lavfi', '-i', `sine=frequency=330:sample_rate=48000:duration=${totalSec}`, wav], { encoding: 'utf8' });
  if (tone.status !== 0) throw new Error(`FFmpeg tone failed: ${tone.stderr}`);
  const spec = path.join(dir, 'film.mdsl');
  fs.writeFileSync(spec, filmToMdsl(film(kind, totalSec, wav)));
  return renderSpec(work, spec, label, 'preview', totalSec);
}

async function renderSpec(work, spec, label, profile, totalSec) {
  const dir = path.join(work, label);
  const cache = path.join(dir, 'cache');
  fs.mkdirSync(cache, { recursive: true });
  const out = path.join(dir, 'film.mp4');

  const quiet = await waitForQuiet();
  const t0 = performance.now();
  const child = spawn(
    process.execPath,
    ['--experimental-strip-types', '--no-warnings', path.join(ROOT, 'scripts', 'render-artistique.mjs'),
      '--spec', spec, '--out', out, '--profile', profile, '--cache-dir', cache, '--preview-dir', path.join(dir, 'preview'), '--port', String(PORT)],
    { cwd: ROOT, stdio: ['ignore', 'pipe', 'pipe'] },
  );
  let log = '';
  child.stdout.on('data', (d) => { log += d; });
  child.stderr.on('data', (d) => { log += d; });
  const stop = startMemorySampler(child.pid);
  const code = await new Promise((resolve, reject) => { child.on('close', resolve); child.on('error', reject); });
  const wallSec = (performance.now() - t0) / 1000;
  const mem = stop();
  if (code !== 0) throw new Error(`Render ${label} failed (exit ${code}):\n${log.slice(-1500)}`);
  const phases = JSON.parse(log.trim().split('\n').findLast((l) => l.startsWith('{"ok"'))).phases;
  const videoSec = streamSec(out, 'v:0');
  return {
    wallSec: round(wallSec), phases,
    outsidePhasesSec: round(wallSec - phases.prepareSec - phases.captureSec - phases.assembleSec),
    loadBeforePct: quiet.loadPct, waitedSec: quiet.waitedSec, peakMb: mem.peakMb, peakHeldBy: mem.who, memSamples: mem.samples, cacheMb: dirMb(cache),
    videoSec: round(videoSec, 3), driftFrames: round(Math.abs(videoSec - streamSec(out, 'a:0')) * FPS, 2),
    lengthErrorFrames: round(Math.abs(videoSec - (totalSec ?? videoSec)) * FPS, 2),
  };
}

function benchLatency() {
  const session = createLivePropSession({
    $schema: 'mde/v6', title: 'Latency',
    scenes: [{ key: 'scene.a', id: 'a', layout: 'punchline', title: 'x', durationSec: 10 }],
  });
  const ms = Array.from({ length: 50 }, (_, i) => session.applyPatch('scene.a', 'title', `t${i}`, 2).latencyMs);
  return { firstMs: round(ms[0], 3), medianMs: round(median(ms), 3), ok: median(ms) < BUDGET.latencyMs };
}

const report = {
  date: new Date().toISOString(),
  machine: { cpu: os.cpus()[0]?.model.trim(), threads: os.cpus().length, ramGb: round(os.totalmem() / 2 ** 30, 1), freeGbAtStart: round(os.freemem() / 2 ** 30, 1) },
  profile: 'preview', passes: PASSES, budget: BUDGET, quiet: QUIET, results: {},
};
if (!FILMS.length && (!ONLY || ONLY === 'latency')) report.results.latency = benchLatency();

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-bench-'));
try {
  for (const [i, spec] of FILMS.entries()) {
    const profile = arg('profile', 'draft');
    const r = spec === 'sdk' ? await renderOnce(work, '2d', LONG_SEC, `film-${i}`) : await renderSpec(work, path.resolve(spec), `film-${i}`, profile);
    report.results[spec] = { ok: true, peakMb: r.peakMb, peakHeldBy: r.peakHeldBy, wallSec: r.wallSec, videoSec: r.videoSec, secPerFilmSec: round(r.wallSec / r.videoSec), cacheMb: r.cacheMb, phases: r.phases, loadBeforePct: r.loadBeforePct };
    console.error(`[bench] ${spec}: ${r.peakMb} MB ${JSON.stringify(r.peakHeldBy)}, ${r.wallSec}s for ${r.videoSec}s`);
  }
  for (const kind of FILMS.length ? [] : ['2d', '3d']) {
    if (ONLY && ONLY !== kind) continue;
    await renderOnce(work, kind, SHORT_SEC, `${kind}-warmup`); // disk and shader caches, not counted
    const short = [];
    const long = [];
    for (let p = 0; p < PASSES; p++) {
      short.push(await renderOnce(work, kind, SHORT_SEC, `${kind}-s${p}`));
      long.push(await renderOnce(work, kind, LONG_SEC, `${kind}-l${p}`));
      console.error(`[bench] ${kind} pass ${p + 1}/${PASSES}: ${short[p].wallSec}s / ${long[p].wallSec}s, ${long[p].peakMb} MB`);
    }
    const all = [...short, ...long];
    const shortMed = median(short.map((r) => r.wallSec));
    const longMed = median(long.map((r) => r.wallSec));
    const secPerFrame = (longMed - shortMed) / ((LONG_SEC - SHORT_SEC) * FPS);
    const spread = Math.max(spreadPct(short.map((r) => r.wallSec)), spreadPct(long.map((r) => r.wallSec)));
    const maxDrift = Math.max(...all.map((r) => r.driftFrames));
    report.results[kind] = {
      secPerFrame: round(secPerFrame, 4), startupSec: round(shortMed - secPerFrame * SHORT_SEC * FPS, 1),
      peakMb: Math.max(...all.map((r) => r.peakMb)), spreadPct: spread,
      captureSpreadPct: Math.max(spreadPct(short.map((r) => r.phases.captureSec)), spreadPct(long.map((r) => r.phases.captureSec))), // informative, not judged
      maxDriftFrames: maxDrift,
      maxLengthErrorFrames: Math.max(...all.map((r) => r.lengthErrorFrames)),
      ok: spread <= BUDGET.spreadPct && maxDrift <= BUDGET.driftFrames, short, long,
    };
  }
} finally {
  fs.rmSync(work, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 });
}

report.ok = Object.values(report.results).every((r) => r.ok);
if (OUT) {
  fs.mkdirSync(path.dirname(path.resolve(OUT)), { recursive: true });
  fs.writeFileSync(OUT, `${JSON.stringify(report, null, 2)}\n`);
}
console.log(JSON.stringify(report, null, 2));
process.exitCode = report.ok ? 0 : 1;
