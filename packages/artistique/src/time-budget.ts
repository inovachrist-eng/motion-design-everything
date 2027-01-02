/**
 * Constrained Time-Budgeting Engine for MDE v6.5.
 * Guarantees 100% of key scene elements finish entering in time to remain
 * fully visible for at least 40% of scene.durationSec, and ensures focus
 * dimming always restores back to opacity: 1 before the scene ends.
 */
import type { SceneCueEvent, TimedCue } from './types.ts';

export interface ConstrainedRevealEntry {
  index: number;
  atSec: number;
  durationSec: number;
  action: 'reveal' | 'focus';
  targetId?: string | number;
  restoreAtSec?: number;
}

export interface TimeBudgetOptions {
  enterDurationSec?: number;
  minVisibleFraction?: number;
  startPadSec?: number;
  endPadSec?: number;
}

/**
 * Returns the maximum start timestamp (seconds) allowed for the last entering
 * element so that all elements remain 100% visible for at least `minVisibleFraction`
 * (default 0.40) of `durationSec`.
 */
export function computeMaxRevealEndSec(
  count: number,
  durationSec: number,
  minVisibleFraction = 0.4,
): number {
  const dur = Math.max(1.5, Number(durationSec) || 4);
  const hardCeiling = dur * (1 - minVisibleFraction - 0.08); // leave ~8% exit/transition buffer
  const densityCap = count <= 1 ? 0.9 : Math.max(1.2, count * 0.55);
  return Number(Math.max(0.4, Math.min(hardCeiling, dur * 0.48, densityCap)).toFixed(3));
}

function resolveWordCueTime(cue: SceneCueEvent, wordCues: TimedCue[]): number | undefined {
  if (!cue.atWord || !wordCues?.length) return undefined;
  const needle = String(cue.atWord).toLowerCase();
  const hit = wordCues.find((w) => String(w.text || '').toLowerCase().includes(needle));
  return hit && typeof hit.startSec === 'number' ? hit.startSec : undefined;
}

/**
 * Computes deterministic reveal/focus timestamps for `count` multi-element items.
 * Even if authored cues are late (e.g., 68% into a 20s scene), entries are clamped
 * inside the visibility budget so cards are never hidden at scene end.
 */
export function computeConstrainedRevealTimes(
  count: number,
  durationSec: number,
  cues: SceneCueEvent[] = [],
  wordCues: TimedCue[] = [],
  opts: TimeBudgetOptions = {},
): ConstrainedRevealEntry[] {
  if (count <= 0) return [];
  const dur = Math.max(1.5, Number(durationSec) || 4);
  const enterDur = opts.enterDurationSec ?? 0.42;
  const minVisible = opts.minVisibleFraction ?? 0.4;
  const startPad = opts.startPadSec ?? 0.18;
  const endPad = opts.endPadSec ?? 0.65;

  const maxRevealEnd = computeMaxRevealEndSec(count, dur, minVisible);
  const maxRevealStart = Math.max(startPad, Math.min(dur * 0.52 - enterDur, maxRevealEnd - enterDur * 0.5));
  const usableSpan = Math.max(0, maxRevealStart - startPad);

  const entries: ConstrainedRevealEntry[] = [];
  for (let i = 0; i < count; i++) {
    const defaultAt =
      count === 1 ? startPad : startPad + (i / (count - 1)) * usableSpan;
    const cue = cues.length >= 2 ? cues[Math.min(i, cues.length - 1)] : undefined;
    const wordAt = cue ? resolveWordCueTime(cue, wordCues) : undefined;
    const rawAt =
      wordAt !== undefined
        ? wordAt
        : cue?.atSec !== undefined
          ? Number(cue.atSec)
          : defaultAt;
    const atSec = Number(Math.max(startPad, Math.min(maxRevealStart, rawAt)).toFixed(3));
    const isFocus = Boolean(cue && (cue.action === 'focus' || typeof cue.focus === 'number'));
    const restoreAtSec = isFocus
      ? Number(Math.min(Math.max(atSec + 0.8, dur - endPad), atSec + Math.max(1.4, dur * 0.22)).toFixed(3))
      : undefined;

    entries.push({
      index: i,
      atSec,
      durationSec: enterDur,
      action: isFocus ? 'focus' : 'reveal',
      targetId: cue?.reveal,
      restoreAtSec,
    });
  }

  return entries;
}

/**
 * Generates balanced default cues strictly bounded inside `[0.25, durationSec * 0.48]`
 * so multi-card scenes always respect the >=40% full-visibility floor.
 */
export function buildBudgetedDefaultCues(durationSec: number, allowFocus = true): SceneCueEvent[] {
  const dur = Math.max(2.0, Number(durationSec) || 4);
  const maxStart = Math.max(0.45, dur * 0.44);
  const c1 = 0.22;
  const c2 = Number(Math.min(maxStart * 0.58, Math.max(0.45, dur * 0.22)).toFixed(2));
  const c3 = Number(Math.min(maxStart, Math.max(0.75, dur * 0.40)).toFixed(2));
  return [
    { atSec: c1, action: 'reveal' },
    { atSec: c2, action: allowFocus ? 'focus' : 'reveal' },
    { atSec: c3, action: 'reveal' },
  ];
}
