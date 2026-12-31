/**
 * Runs a command under monotonic wall-clock timing, saves raw stdout/stderr log,
 * samples total WorkingSet memory across the entire render process tree (node/chrome/moteur-3d/ms-2d/ms-audio/ffmpeg),
 * and optionally verifies an output MP4 with ffprobe.
 */
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const args = process.argv.slice(2);
const opt = (name, def = '') => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};

const sep = args.indexOf('--');
if (sep < 0 || sep === args.length - 1) {
  console.error('Usage: node monitor-run.mjs --log <file> --mem <json> [--mp4 <out.mp4>] [--cwd <dir>] -- <cmd> [args...]');
  process.exit(1);
}

const logPath = opt('log');
const memPath = opt('mem');
const mp4Path = opt('mp4');
const cwd = opt('cwd', process.cwd());
const cmd = args[sep + 1];
const cmdArgs = args.slice(sep + 2);

fs.mkdirSync(path.dirname(logPath), { recursive: true });
if (memPath) fs.mkdirSync(path.dirname(memPath), { recursive: true });

const logStream = fs.createWriteStream(logPath, { flags: 'w' });
const t0 = performance.now();

const child = spawn(cmd, cmdArgs, {
  cwd,
  env: { ...process.env },
  stdio: ['ignore', 'pipe', 'pipe'],
  windowsHide: true,
});

child.stdout.on('data', (d) => {
  logStream.write(d);
  process.stdout.write(d);
});
child.stderr.on('data', (d) => {
  logStream.write(d);
  process.stderr.write(d);
});

const samples = [];
let peakTotalMb = 0;
let peakByName = {};
let sawChrome = false;
let sampling = false;

const sampleTimer = setInterval(() => {
  if (sampling) return;
  sampling = true;
  try {
    const ps = spawnSync('powershell', [
      '-NoProfile',
      '-Command',
      `Get-Process -Name node,chrome,chromium,moteur-3d,ms-2d,ms-audio,ffmpeg -ErrorAction SilentlyContinue | ForEach-Object { "$($_.ProcessName):$($_.WorkingSet64)" }`,
    ], { encoding: 'utf8', timeout: 3000, windowsHide: true });
    const lines = (ps.stdout || '').split(/\r?\n/).filter(Boolean);
    let totalBytes = 0;
    const byName = {};
    for (const line of lines) {
      const [name, bStr] = line.split(':');
      const b = Number(bStr) || 0;
      totalBytes += b;
      const key = (name || '').toLowerCase();
      byName[key] = (byName[key] || 0) + b;
      if (key.includes('chrom')) sawChrome = true;
    }
    const totalMb = Number((totalBytes / 1048576).toFixed(1));
    if (totalMb > peakTotalMb) peakTotalMb = totalMb;
    for (const [k, v] of Object.entries(byName)) {
      const mb = Number((v / 1048576).toFixed(1));
      if (mb > (peakByName[k] || 0)) peakByName[k] = mb;
    }
    samples.push({ tMs: Math.round(performance.now() - t0), totalMb });
  } catch {
    // ignore sampling hiccup
  } finally {
    sampling = false;
  }
}, 1500);

child.on('close', (code) => {
  clearInterval(sampleTimer);
  const wallMs = Math.round(performance.now() - t0);
  let ffprobe = null;
  if (code === 0 && mp4Path && fs.existsSync(mp4Path)) {
    const pr = spawnSync('ffprobe', [
      '-v', 'error',
      '-show_entries', 'format=duration,size,bit_rate:stream=codec_type,codec_name,width,height,r_frame_rate,nb_frames,pix_fmt,sample_rate,channels',
      '-of', 'json',
      mp4Path,
    ], { encoding: 'utf8', timeout: 15_000 });
    if (pr.status === 0) {
      try { ffprobe = JSON.parse(pr.stdout); } catch { /* ignore */ }
    }
  }
  const summary = {
    exitCode: code,
    wallMs,
    wallSec: Number((wallMs / 1000).toFixed(2)),
    peakTotalMb,
    peakByName,
    sawChrome,
    sampleCount: samples.length,
    ffprobe,
    samples,
  };
  if (memPath) fs.writeFileSync(memPath, JSON.stringify(summary, null, 2) + '\n', 'utf8');
  logStream.write(`\n--- MONITOR SUMMARY ---\nexit=${code} wallSec=${summary.wallSec} peakTotalMb=${peakTotalMb} sawChrome=${sawChrome}\n`);
  logStream.end();
  console.log(`\n[monitor] exit=${code} wallSec=${summary.wallSec}s peakTotalMb=${peakTotalMb}MB sawChrome=${sawChrome}`);
  process.exit(code ?? 1);
});
