/**
 * Pure timeline silence helpers and native bridge to `ms-audio silences`.
 * All timestamps are in seconds of the original take unless stated otherwise.
 */
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

export const STEP_SEC = 0.01;

export type SilenceInterval = [number, number];

export interface SilenceOptions {
  finesse_db: number;
  margin_sec: number;
  join_sec: number;
  min_speech_sec: number;
  keep_join_sec: number;
  tail_pad_sec: number;
  silences_enabled: boolean;
}

export interface SilenceReport {
  duration_sec: number;
  sample_rate: number;
  step_sec: number;
  speech: SilenceInterval[];
  kept: SilenceInterval[];
  gaps: SilenceInterval[];
  kept_duration_sec: number;
  cut_duration_sec: number;
  active_ratio: number;
  options: SilenceOptions;
  elapsed_ms: number;
}

const round3 = (x: number): number => Math.round(x * 1000) / 1000;

/** Merge overlapping or nearby intervals separated by at most `maxGap` seconds. */
export function mergeIntervals(intervals: readonly SilenceInterval[], maxGap = 0.02): SilenceInterval[] {
  const sorted = intervals.map(([a, b]): SilenceInterval => [a, b]).sort((x, y) => x[0] - y[0]);
  const out: SilenceInterval[] = [];
  for (const [a, b] of sorted) {
    const last = out.at(-1);
    if (last && a <= last[1] + maxGap) {
      last[1] = Math.max(last[1], b);
    } else {
      out.push([a, b]);
    }
  }
  return out;
}

/** Subtract `removed` intervals from `kept`, discarding slivers `<= 0.05 s`. */
export function subtractIntervals(
  kept: readonly SilenceInterval[],
  removed: readonly SilenceInterval[],
): SilenceInterval[] {
  let result = kept.map(([a, b]): SilenceInterval => [a, b]);
  for (const [r0, r1] of removed) {
    const next: SilenceInterval[] = [];
    for (const [a, b] of result) {
      if (r1 <= a || r0 >= b) {
        next.push([a, b]);
      } else {
        if (r0 - a > 0.05) next.push([a, r0]);
        if (b - r1 > 0.05) next.push([r1, b]);
      }
    }
    result = next;
  }
  return result;
}

/** Compute the final kept intervals from speech segments, margins, cuts, and restored spans. */
export function computeKeptIntervals(
  speech: readonly SilenceInterval[],
  durationSec: number,
  options: {
    marginSec?: number;
    joinSec?: number;
    removed?: readonly SilenceInterval[];
    restored?: readonly SilenceInterval[];
    silencesEnabled?: boolean;
  } = {},
): SilenceInterval[] {
  const margin = options.marginSec ?? 0.08;
  const join = options.joinSec ?? 0.09;
  const removed = options.removed ?? [];
  const restored = options.restored ?? [];
  const silencesEnabled = options.silencesEnabled ?? true;
  const dur = Math.max(0, durationSec);

  const base: SilenceInterval[] = silencesEnabled
    ? mergeIntervals(
        speech.map(([a, b]) => [Math.max(0, a - margin), Math.min(dur, b + margin)]),
        join,
      )
    : dur > 0
      ? [[0, dur]]
      : [];

  if (silencesEnabled && base.length > 0) {
    const last = base.at(-1)!;
    last[1] = Math.min(dur, last[1] + 0.3);
  }

  const combined = restored.length > 0 ? mergeIntervals([...base, ...restored], 0.001) : base;
  return subtractIntervals(combined, removed).map(([a, b]) => [round3(a), round3(b)]);
}

/** Return silence gaps (> 0.05 s) between kept intervals over `[0, durationSec]`. */
export function silenceGaps(kept: readonly SilenceInterval[], durationSec: number): SilenceInterval[] {
  const gaps: SilenceInterval[] = [];
  let pos = 0;
  for (const [a, b] of kept) {
    if (a - pos > 0.05) gaps.push([round3(pos), round3(a)]);
    pos = Math.max(pos, b);
  }
  if (durationSec - pos > 0.05) gaps.push([round3(pos), round3(durationSec)]);
  return gaps;
}

/** Total kept duration in seconds. */
export function keptDuration(kept: readonly SilenceInterval[]): number {
  return kept.reduce((sum, [a, b]) => sum + Math.max(0, b - a), 0);
}

/** Project a take timestamp onto the compacted montage timeline. */
export function takeToMontageTime(t: number, kept: readonly SilenceInterval[]): number {
  let acc = 0;
  for (const [a, b] of kept) {
    if (t < b) return acc + Math.max(0, t - a);
    acc += Math.max(0, b - a);
  }
  return acc;
}

/** Project a compacted montage timestamp back onto the original take. */
export function montageToTakeTime(m: number, kept: readonly SilenceInterval[]): number {
  let acc = 0;
  for (const [a, b] of kept) {
    const len = Math.max(0, b - a);
    if (m < acc + len) return a + (m - acc);
    acc += len;
  }
  return kept.length > 0 ? kept.at(-1)![1] : 0;
}

/** Return true when `t` lies within any half-open interval `[a, b)`. */
export function isInIntervals(t: number, intervals: readonly SilenceInterval[]): boolean {
  return intervals.some(([a, b]) => t >= a && t < b);
}

/** Invoke the native `ms-audio silences` binary and parse its JSON `SilenceReport`. */
export async function detectSilencesWithBinary(
  audioPath: string,
  binPath = 'ms-audio',
  opts: Partial<Pick<SilenceOptions, 'finesse_db' | 'margin_sec' | 'join_sec' | 'min_speech_sec'>> = {},
): Promise<SilenceReport> {
  const args = ['silences', audioPath];
  if (opts.finesse_db !== undefined) args.push('--finesse', String(opts.finesse_db));
  if (opts.margin_sec !== undefined) args.push('--margin', String(opts.margin_sec));
  if (opts.join_sec !== undefined) args.push('--join', String(opts.join_sec));
  if (opts.min_speech_sec !== undefined) args.push('--min-speech', String(opts.min_speech_sec));

  const { stdout } = await promisify(execFile)(binPath, args, {
    timeout: 60_000,
    maxBuffer: 16 * 1024 * 1024,
  });
  const parsed = JSON.parse(stdout) as SilenceReport;
  if (
    !parsed ||
    !Array.isArray(parsed.kept) ||
    !Array.isArray(parsed.gaps) ||
    typeof parsed.duration_sec !== 'number'
  ) {
    throw new Error('Invalid SilenceReport returned by ms-audio silences.');
  }
  return parsed;
}
