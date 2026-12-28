/**
 * The beat of a piece of music, heard by FFmpeg and counted here: no other program, nothing to install.
 * The strength of each instant is how much louder it gets, in the bass and everywhere; the tempo is the step at which these rises repeat.
 */
import { spawn } from 'node:child_process';

const RATE = 11_025;
const HOP = 110;
const PER_SEC = RATE / HOP;
/** Enough to know a tempo; the beats are then placed on the whole piece. */
const MAX_SEC = 600;

export interface Rhythm { seconds: number; bpm: number | null; confidence: number; first_beat: number; beats: number[]; hits: { at: number; force: number }[] }

/** Mono sound of a file, as numbers between -1 and 1. */
async function listen(file: string): Promise<Float32Array> {
  const child = spawn('ffmpeg', ['-v', 'error', '-t', String(MAX_SEC), '-i', file, '-ac', '1', '-ar', String(RATE), '-f', 'f32le', 'pipe:1']);
  const parts: Buffer[] = [];
  let said = '';
  child.stdout.on('data', (d: Buffer) => parts.push(d));
  child.stderr.on('data', (d: Buffer) => { said += d; });
  const code = await new Promise<number | null>((done, fail) => { child.on('error', fail); child.on('close', done); });
  if (code !== 0) throw new Error(`This sound cannot be read: ${said.trim().split(/\r?\n/).pop() ?? code}`);
  const all = Buffer.concat(parts);
  return new Float32Array(all.buffer.slice(all.byteOffset, all.byteOffset + all.byteLength - (all.byteLength % 4)));
}

/** How much louder each hundredth of a second is than the one before. */
function rises(sound: Float32Array): Float64Array {
  const n = Math.floor(sound.length / HOP);
  const out = new Float64Array(n);
  let [bass, low, lowBefore, allBefore] = [0, 0, 0, 0];
  for (let i = 0; i < n; i++) {
    let all = 0;
    low = 0;
    for (let j = i * HOP; j < (i + 1) * HOP; j++) {
      const x = sound[j]!;
      bass += (x - bass) * 0.08; // about 150 Hz
      low += bass * bass;
      all += x * x;
    }
    const [l, a] = [Math.log1p(1000 * Math.sqrt(low / HOP)), Math.log1p(1000 * Math.sqrt(all / HOP))];
    if (i > 0) out[i] = Math.max(0, l - lowBefore) + 0.5 * Math.max(0, a - allBefore);
    [lowBefore, allBefore] = [l, a];
  }
  return out;
}

/** The rises read from a sound already in numbers: what the tests check. */
export function rhythmOf(sound: Float32Array): Rhythm {
  const force = rises(sound);
  const seconds = sound.length / RATE;
  const at = (x: number) => { const i = Math.floor(x); return (force[i] ?? 0) + ((force[i + 1] ?? 0) - (force[i] ?? 0)) * (x - i); };
  // A held note trembles a little: only a real rise counts as a hit.
  const top = Math.max(0.6, [...force].sort((a, b) => b - a)[Math.floor(force.length * 0.002)] ?? 0);

  const hits: Rhythm['hits'] = [];
  for (let i = 1; i < force.length - 1; i++) {
    const f = force[i]! / top;
    if (f < 0.25 || force[i]! < force[i - 1]! || force[i]! < force[i + 1]!) continue;
    const last = hits.at(-1);
    if (last && i / PER_SEC - last.at < 0.08) { if (f > last.force) hits[hits.length - 1] = { at: i / PER_SEC, force: f }; continue; }
    hits.push({ at: i / PER_SEC, force: f });
  }

  // A beat grid is good when what falls on it is strong, and what falls between is not.
  const grid = (bpm: number, phase: number) => {
    const step = (60 / bpm) * PER_SEC;
    let [on, off, n] = [0, 0, 0];
    for (let x = phase * step; x < force.length - 1; x += step) { on += Math.max(at(x), at(x - 1), at(x + 1)); off += at(x + step / 3) + at(x + (2 * step) / 3); n++; }
    return n ? (on - off / 2) / n : 0;
  };
  const best = (from: number, to: number, by: number) => {
    let found = { bpm: 0, phase: 0, score: -Infinity };
    for (let bpm = from; bpm <= to; bpm += by) for (let k = 0; k < 24; k++) {
      // Of two grids as good, the one nearer to an ordinary pace.
      const score = grid(bpm, k / 24) * Math.exp(-0.5 * (Math.log2(bpm / 120) / 0.9) ** 2);
      if (score > found.score) found = { bpm, phase: k / 24, score };
    }
    return found;
  };
  const clear = seconds >= 3 && hits.length >= 6;
  // Two hundredths of a beat per minute are a tenth of a second after five minutes: searched finer and finer.
  let found = clear ? best(60, 190, 0.5) : undefined;
  if (found) found = best(found.bpm - 0.5, found.bpm + 0.5, 0.05);
  const confidence = found ? Math.max(0, Math.min(1, found.score / top)) : 0;
  if (!found || confidence < 0.12) return { seconds: round(seconds), bpm: null, confidence: round(confidence), first_beat: 0, beats: [], hits: hits.map(tidy) };
  const near = Math.round(found.bpm);
  if (Math.abs(found.bpm - near) <= 0.15) found = { ...best(near, near, 1) };
  const step = 60 / found.bpm;
  let first = found.phase * step;
  // The grid begins with the piece, not a beat later because of a rounding.
  if (step - first < 0.03) first = 0;
  const beats: number[] = [];
  for (let x = first; x < seconds; x += step) beats.push(round(x));
  return { seconds: round(seconds), bpm: round(found.bpm), confidence: round(confidence), first_beat: round(first), beats, hits: hits.map(tidy) };
}
const round = (x: number) => Math.round(x * 1000) / 1000;
const tidy = (h: { at: number; force: number }) => ({ at: round(h.at), force: Math.round(Math.min(1, h.force) * 100) / 100 });

export const analyseRhythm = async (file: string): Promise<Rhythm> => rhythmOf(await listen(file));
