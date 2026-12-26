/**
 * Endurance test: repeats a short project until it lasts N minutes, each copy slightly different
 * so that nothing comes from the cache, then renders it while recording memory.
 *   node --experimental-strip-types scripts/mde8-long-bench.mts <project.json> <narration.wav> <minutes> <profile> <new or own folder>
 */
import { execFile, execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { sha256File } from '../packages/mde-core/src/node/load-project.ts';
import { checkSync, PROFILES, readFilm, renderFilm, type RenderProfile } from '../packages/mde-render/src/film.ts';

const [file, wav, minutes, profile, dir] = process.argv.slice(2) as [string, string, string, RenderProfile, string];
fs.mkdirSync(dir, { recursive: true });
const project = JSON.parse(fs.readFileSync(file, 'utf8'));
const base = path.dirname(path.resolve(file));
const tr = JSON.parse(fs.readFileSync(path.resolve(base, project.transcriptRef), 'utf8'));
const copies = Math.ceil((Number(minutes) * 60) / (tr.durationSamples / tr.sampleRate));

const audio = path.join(dir, 'long.wav');
execFileSync('ffmpeg', ['-v', 'error', '-y', '-stream_loop', String(copies - 1), '-i', wav, '-c:a', 'pcm_s16le', audio]);
const words = [];
for (let c = 0; c < copies; c++) for (const w of tr.words) words.push({ ...w, start: w.start + c * tr.durationSamples, end: w.end + c * tr.durationSamples });
fs.writeFileSync(path.join(dir, 'long.transcript.json'), JSON.stringify({ ...tr, audioSha256: sha256File(audio), durationSamples: tr.durationSamples * copies, words }));

const rename = (x: unknown, c: number): unknown => {
  if (Array.isArray(x)) return x.map((y) => rename(y, c));
  if (!x || typeof x !== 'object') return x;
  return Object.fromEntries(Object.entries(x).map(([k, v]) => {
    if ((k === 'key' || k === 'sharedKey') && typeof v === 'string') return [k, `${v}-${c}`];
    if (k === 'subject' && typeof v === 'string') { const [o, ...part] = v.split('.'); return [k, [`${o}-${c}`, ...part].join('.')]; }
    if (k === 'source' && typeof v === 'string') return [k, `${v} ${c + 1}`];
    if (k === 'detail' && typeof v === 'string') return [k, `copie ${c + 1}`]; // must stay inside its box
    if (k === 'text' && typeof v === 'string') return [k, `${v} ${c + 1}`];
    return [k, rename(v, c)];
  }));
};
const acts = Array.from({ length: copies }, (_, c) => rename(project.acts, c) as object[]).flat();
for (const a of Object.values<any>(project.assets)) { a.src = path.resolve(base, a.src); a.manifest = path.resolve(base, a.manifest); }
const long = path.join(dir, 'long.mde8.json');
fs.writeFileSync(long, JSON.stringify({ ...project, transcriptRef: './long.transcript.json', acts }));

// Memory of this process and of everything it started (Chrome, FFmpeg).
const t0 = Date.now();
const samples: { sec: number; mb: number }[] = [];
const script = `$all = Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,WorkingSetSize; $ids = @(${process.pid}); $sum = 0; while ($ids.Count) { $sum += ($all | Where-Object { $ids -contains $_.ProcessId } | Measure-Object WorkingSetSize -Sum).Sum; $ids = @($all | Where-Object { $ids -contains $_.ParentProcessId -and $_.ProcessId -ne $PID } | ForEach-Object ProcessId) }; [math]::Round($sum / 1MB)`;
const timer = setInterval(() => execFile('powershell', ['-NoProfile', '-Command', script], (e, out) => { if (!e) { samples.push({ sec: Math.round((Date.now() - t0) / 1000), mb: Number(out) }); fs.writeFileSync(path.join(dir, 'memory.json'), JSON.stringify(samples)); } }), 20_000);

const out = path.join(dir, `long-${profile}.mp4`);
try {
  const res = await renderFilm(readFilm(long), { audio, out, profile, cacheDir: path.join(dir, 'cache', 'segments') });
  const errors = res.diagnostics.filter((d) => d.severity === 'error').map((d) => `${d.code} ${d.rootCause}`);
  const after = samples.filter((s) => s.sec > 300).map((s) => s.mb);
  const half = after.length >> 1;
  const mean = (a: number[]) => Math.round(a.reduce((x, y) => x + y, 0) / Math.max(1, a.length));
  console.log(JSON.stringify({
    ok: res.ok, errors, stats: res.stats, audioGapSec: res.ok ? checkSync(out, { num: Math.min(24, PROFILES[profile].maxFps), den: 1 }) : null,
    memoryMb: { samples: after.length, firstHalf: mean(after.slice(0, half)), secondHalf: mean(after.slice(half)), peak: Math.max(0, ...samples.map((s) => s.mb)) },
  }, null, 2));
  process.exitCode = res.ok ? 0 : 1;
} finally { clearInterval(timer); }
