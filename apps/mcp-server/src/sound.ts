/** What can be known of a sound without hearing it: how loud, where it is silent, whether it is cut. Said in a few lines. */
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

const run = promisify(execFile);
const round = (x: number) => Math.round(x * 10) / 10;

export interface Heard {
  seconds: number; loudness_lufs: number | null; peak_db: number | null;
  /** One number per step, from 0 (silent) to 9 (full): the shape of the sound, read at a glance. */
  shape: string; step_sec: number; silences: string[]; to_fix: string[]; heard_by_nobody: true;
}

/** Reads what FFmpeg says of a sound. Apart, to be checked without a file. */
export function read(said: string): Heard {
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
    ...(top !== null && top > -0.9 ? ['The peak is over -1 dB: it may crackle'] : []),
    ...(cut !== null && cut > -32 ? ['The sound stops at once at the end: add a fade of 0.3 s'] : []),
  ];
  return { seconds: round(seconds), loudness_lufs: loud, peak_db: top, shape, step_sec: step, silences: silences.slice(0, 12), to_fix, heard_by_nobody: true };
}

export async function soundOf(file: string): Promise<Heard> {
  const ask = (args: string[]) => run('ffmpeg', ['-hide_banner', '-nostats', ...args], { timeout: 120_000, maxBuffer: 50e6 }).then((r) => r.stderr);
  const [whole, end] = await Promise.all([
    ask(['-i', file, '-vn', '-af', 'silencedetect=n=-50dB:d=0.15,ebur128=peak=true:framelog=info', '-f', 'null', '-']),
    // The last instants, alone: a sound that is still loud there is cut.
    ask(['-sseof', '-0.04', '-i', file, '-vn', '-af', 'asetnsamples=n=100000:p=0,astats=metadata=1,ametadata=print:key=lavfi.astats.Overall.RMS_level', '-f', 'null', '-']).catch(() => ''),
  ]);
  if (!/ebur128/.test(whole)) throw new Error('This file has no sound');
  return read(`${whole.replace(/^(?!.*(TARGET|silence_|I:|Peak:|Summary)).*$/gm, '')}\n${end.split('\n').filter((l) => l.includes('RMS_level')).join('\n')}`);
}
