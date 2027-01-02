/** What can be known of a sound without hearing it: how loud, where it is silent, whether it is cut. Said in a few lines. */
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const run = promisify(execFile);
const round = (x: number) => Math.round(x * 10) / 10;
const round2 = (x: number) => Math.round(x * 100) / 100;
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');

/** Locates the native pure-Rust `ms-audio` binary if available. */
export function findMsAudioBin(): string | null {
  const exe = process.platform === 'win32' ? 'ms-audio.exe' : 'ms-audio';
  const candidates = [
    process.env.MDE_MS_AUDIO,
    // In the downloaded package the engine is moteur/, and the programs beside it in outils/ (scripts/make-package.mjs).
    path.join(REPO_ROOT, '..', 'outils', 'audio', exe),
    path.join(REPO_ROOT, 'target', 'release', exe),
    path.join(REPO_ROOT, 'target', 'debug', exe),
  ].filter((p): p is string => Boolean(p));
  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) return candidate;
  }
  return null;
}

interface MsAudioAnalysis {
  duration_sec: number;
  sample_rate: number;
  channels: number;
  loudness_lufs: number | null;
  true_peak_db: number | null;
  sub_bass_db: number | null;
  low_hits: number[];
  high_hits: number[];
  shape: string;
  silences: [number, number][];
  abrupt_end: boolean;
  warnings: string[];
  elapsed_ms: number;
}

export interface Heard {
  seconds: number; loudness_lufs: number | null; peak_db: number | null;
  /** One number per step, from 0 (silent) to 9 (full): the shape of the sound, read at a glance. */
  shape: string; step_sec: number; silences: string[]; to_fix: string[]; heard_by_nobody: true;
  /** Low-band (25-120 Hz) mean RMS level in dBFS. */
  sub_bass_db: number | null;
  /** Seconds of sharp low-band (25-120 Hz) impact transients. */
  low_hits: number[];
  /** Seconds of sharp high-band (2-8 kHz) transients. */
  high_hits: number[];
  /** Warnings when expected cue/cut times have no detected hit within ±0.07 s. */
  sync_warnings: string[];
  /** Five key timestamps for a human ear to spot-check. */
  five_moments: string[];
}

export interface BandReading {
  meanDb: number | null;
  hits: number[];
}

/** Parses ametadata RMS_level lines into mean dBFS and sharp transient hit times. */
export function parseBand(text: string): BandReading {
  const frames: [number, number][] = [];
  let t = 0;
  for (const line of text.split(/\r?\n/)) {
    const pt = /pts_time:\s*([\d.]+)/.exec(line);
    if (pt) { t = Number(pt[1]); continue; }
    const rms = /lavfi\.astats\.Overall\.RMS_level=(-?[\d.]+|-inf)/.exec(line);
    if (rms) {
      const db = rms[1] === '-inf' ? -90 : Math.max(-90, Number(rms[1]));
      if (Number.isFinite(db)) frames.push([t, db]);
    }
  }
  if (!frames.length) return { meanDb: null, hits: [] };
  const linSum = frames.reduce((acc, [, db]) => acc + Math.pow(10, db / 10), 0);
  const meanLin = linSum / frames.length;
  const meanDb = meanLin > 1e-9 ? round(10 * Math.log10(meanLin)) : -90;

  const hits: number[] = [];
  let lastHit = -1;
  if (frames[0]![1] > -36) {
    hits.push(round2(frames[0]![0]));
    lastHit = frames[0]![0];
  }
  for (let i = 1; i < frames.length; i++) {
    const [nowT, nowDb] = frames[i]!;
    const prevDb = frames[i - 1]![1];
    // Onset: rises by >= 8 dB in one ~30ms window and reaches above -36 dBFS (and above floor)
    if (nowDb > -36 && nowDb - prevDb >= 8 && nowT - lastHit >= 0.14) {
      hits.push(round2(nowT));
      lastHit = nowT;
      if (hits.length >= 512) break;
    }
  }
  return { meanDb, hits };
}

/** Picks five representative timestamps across a sound for human spot-checking. */
export function fiveMoments(seconds: number, hits: number[] = [], silences: string[] = []): string[] {
  if (seconds <= 0) return [];
  const chosen = new Set<string>();
  const add = (sec: number) => {
    const clamped = Math.min(Math.max(0, sec), seconds);
    chosen.add(`${round(clamped)}s`);
  };
  add(0.1 * seconds);
  for (const h of hits.slice(0, 2)) add(h);
  if (silences.length) {
    const start = Number(silences[0]!.split('-')[0]);
    if (Number.isFinite(start)) add(start);
  }
  for (const frac of [0.3, 0.5, 0.75, 0.95]) {
    if (chosen.size >= 5) break;
    add(frac * seconds);
  }
  return [...chosen].slice(0, 5).sort((a, b) => Number.parseFloat(a) - Number.parseFloat(b));
}

/** Checks whether expected cue/cut seconds have a nearby detected hit within ±0.07 s. */
export function checkSync(cues: number[] | undefined, hits: number[]): string[] {
  if (!cues?.length) return [];
  const warnings: string[] = [];
  for (const cue of cues) {
    if (!hits.some((h) => Math.abs(h - cue) <= 0.07)) {
      warnings.push(`No hit within ±0.07s of ${round2(cue)}s`);
      if (warnings.length >= 8) break;
    }
  }
  return warnings;
}

/** Reads what FFmpeg says of a sound. Apart, to be checked without a file. */
export function read(
  said: string,
  extra?: { low?: BandReading; high?: BandReading; cues?: number[] },
): Heard {
  const last = (re: RegExp) => { const all = [...said.matchAll(re)]; return all.length ? Number(all.at(-1)![1]) : null; };
  const levels = [...said.matchAll(/t:\s*([\d.]+)\s+TARGET:.*?M:\s*(-?[\d.]+|nan|-inf)/g)].map((m) => [Number(m[1]), Number(m[2])] as const);
  const seconds = levels.at(-1)?.[0] ?? 0;
  const summary = said.slice(said.lastIndexOf('Summary:'));
  const whole = /I:\s*(-?[\d.]+) LUFS/.exec(summary);
  const peak = /Peak:\s*(-?[\d.]+) dBFS/.exec(summary);
  const loud = whole ? Number(whole[1]) : null;
  const top = peak ? Number(peak[1]) : null;
  const step = seconds > 60 ? 5 : seconds > 20 ? 1 : 0.5;
  const shape = Array.from({ length: Math.ceil(seconds / step) }, (_, i) => {
    const here = levels.filter(([t]) => t > i * step && t <= (i + 1) * step).map(([, l]) => (Number.isFinite(l) ? l : -70));
    return here.length ? String(Math.min(9, Math.max(0, Math.round((Math.max(...here) + 46) / 4)))) : '';
  }).join('');
  const starts = [...said.matchAll(/silence_start: (-?[\d.]+)/g)].map((m) => Math.max(0, Number(m[1])));
  const ends = [...said.matchAll(/silence_end: ([\d.]+)/g)].map((m) => Number(m[1]));
  const silences = starts.map((s, i) => `${round(s)}-${round(ends[i] ?? seconds)}`);
  const cut = last(/lavfi\.astats\.Overall\.RMS_level=(-?[\d.]+)/g);
  const to_fix = [
    ...(loud === null || loud < -60 ? ['Nothing is heard: the sound is missing or silent'] : loud < -18 ? [`Too quiet: raise it by ${round(-15 - loud)} dB (aim at -16 to -14 LUFS)`] : loud > -13 ? [`Too loud: lower it by ${round(loud + 15)} dB`] : []),
    ...(top !== null && top > -1.0 ? ['The peak is over -1 dB: it may crackle'] : []),
    ...(cut !== null && cut > -32 ? ['The sound stops at once at the end: add a fade of 0.3 s'] : []),
  ];
  const low_hits = extra?.low?.hits ?? [];
  const high_hits = extra?.high?.hits ?? [];
  const allHits = [...new Set([...low_hits, ...high_hits])].sort((a, b) => a - b);
  return {
    seconds: round(seconds),
    loudness_lufs: loud,
    peak_db: top,
    shape,
    step_sec: step,
    silences: silences.slice(0, 12),
    to_fix,
    heard_by_nobody: true,
    sub_bass_db: extra?.low?.meanDb ?? null,
    low_hits,
    high_hits,
    sync_warnings: checkSync(extra?.cues, allHits),
    five_moments: fiveMoments(seconds, allHits, silences),
  };
}

export type SoundReading = Heard;

/** Runs the pure-Rust `ms-audio analyze` binary and maps its output to the `Heard` / `SoundReading` shape. */
export async function readWithMsAudio(file: string, opts?: { cues?: number[] }): Promise<Heard> {
  const bin = findMsAudioBin();
  if (!bin) throw new Error('ms-audio binary not found');
  const { stdout } = await run(bin, ['analyze', file], { timeout: 120_000, maxBuffer: 50e6 });
  const data = JSON.parse(stdout) as MsAudioAnalysis;
  const seconds = round(data.duration_sec);
  const low_hits = Array.isArray(data.low_hits) ? data.low_hits : [];
  const high_hits = Array.isArray(data.high_hits) ? data.high_hits : [];
  const allHits = [...new Set([...low_hits, ...high_hits])].sort((a, b) => a - b);
  const silences = (Array.isArray(data.silences) ? data.silences : []).map(([s, e]) => `${round(s)}-${round(e)}`);
  return {
    seconds,
    loudness_lufs: data.loudness_lufs,
    peak_db: data.true_peak_db,
    shape: data.shape,
    step_sec: 0.2,
    silences: silences.slice(0, 12),
    to_fix: Array.isArray(data.warnings) ? data.warnings : [],
    heard_by_nobody: true,
    sub_bass_db: data.sub_bass_db,
    low_hits,
    high_hits,
    sync_warnings: checkSync(opts?.cues, allHits),
    five_moments: fiveMoments(seconds, allHits, silences),
  };
}

export async function soundOf(file: string, opts?: { cues?: number[] }): Promise<Heard> {
  if (findMsAudioBin()) {
    try {
      return await readWithMsAudio(file, opts);
    } catch {
      // Fall back cleanly to FFmpeg path on any ms-audio error.
    }
  }
  const ask = (args: string[]) => run('ffmpeg', ['-hide_banner', '-nostats', ...args], { timeout: 120_000, maxBuffer: 50e6 }).then((r) => r.stderr);
  const band = (filter: string) => run('ffmpeg', [
    '-hide_banner', '-nostats', '-v', 'error', '-i', file, '-vn',
    '-af', `${filter},asetnsamples=n=1440:p=0,astats=metadata=1:reset=1,ametadata=print:key=lavfi.astats.Overall.RMS_level:file=-`,
    '-f', 'null', '-',
  ], { timeout: 120_000, maxBuffer: 50e6 }).then((r) => parseBand(r.stdout)).catch(() => ({ meanDb: null, hits: [] }));

  const [whole, end, low, high] = await Promise.all([
    ask(['-i', file, '-vn', '-af', 'silencedetect=n=-50dB:d=0.15,ebur128=peak=true:framelog=info', '-f', 'null', '-']),
    // The last instants, alone: a sound that is still loud there is cut.
    ask(['-sseof', '-0.04', '-i', file, '-vn', '-af', 'asetnsamples=n=100000:p=0,astats=metadata=1,ametadata=print:key=lavfi.astats.Overall.RMS_level', '-f', 'null', '-']).catch(() => ''),
    band('highpass=f=25,lowpass=f=120'),
    band('highpass=f=2000,lowpass=f=8000'),
  ]);
  if (!/ebur128/.test(whole)) throw new Error('This file has no sound');
  return read(
    `${whole.replace(/^(?!.*(TARGET|silence_|I:|Peak:|Summary)).*$/gm, '')}\n${end.split('\n').filter((l) => l.includes('RMS_level')).join('\n')}`,
    { low, high, cues: opts?.cues },
  );
}
