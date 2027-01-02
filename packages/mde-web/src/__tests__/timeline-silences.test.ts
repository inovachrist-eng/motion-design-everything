import { describe, expect, it } from 'vitest';
import {
  computeKeptIntervals,
  isInIntervals,
  keptDuration,
  mergeIntervals,
  montageToTakeTime,
  silenceGaps,
  subtractIntervals,
  takeToMontageTime,
  STEP_SEC,
} from '../timeline-silences.ts';

describe('timeline-silences', () => {
  it('exposes the 10ms step constant', () => {
    expect(STEP_SEC).toBe(0.01);
  });

  it('merges overlapping and close intervals', () => {
    expect(
      mergeIntervals(
        [
          [2.0, 3.0],
          [0.5, 1.0],
          [1.05, 1.5],
        ],
        0.1,
      ),
    ).toEqual([
      [0.5, 1.5],
      [2.0, 3.0],
    ]);
  });

  it('subtracts removed spans and drops tiny slivers', () => {
    expect(subtractIntervals([[0.0, 2.0]], [[0.8, 1.2]])).toEqual([
      [0.0, 0.8],
      [1.2, 2.0],
    ]);
    expect(subtractIntervals([[0.0, 2.0]], [[0.03, 1.97]])).toEqual([]);
  });

  it('computes kept intervals, tail padding, gaps, and round-trips timestamps', () => {
    const kept = computeKeptIntervals(
      [
        [0.5, 1.5],
        [2.5, 3.5],
      ],
      4.0,
      { marginSec: 0.08, joinSec: 0.09 },
    );
    expect(kept).toEqual([
      [0.42, 1.58],
      [2.42, 3.88],
    ]);
    expect(silenceGaps(kept, 4.0)).toEqual([
      [0, 0.42],
      [1.58, 2.42],
      [3.88, 4],
    ]);
    expect(keptDuration(kept)).toBeCloseTo(2.62, 5);

    const takeTime = 2.9;
    const montageTime = takeToMontageTime(takeTime, kept);
    expect(montageToTakeTime(montageTime, kept)).toBeCloseTo(takeTime, 6);
    expect(isInIntervals(takeTime, kept)).toBe(true);
    expect(isInIntervals(0.1, kept)).toBe(false);
  });

  it('keeps the whole duration when silences are disabled', () => {
    expect(computeKeptIntervals([[1.0, 2.0]], 5.0, { silencesEnabled: false })).toEqual([[0, 5]]);
  });
});
