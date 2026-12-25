export interface ScrubbableTimeline {
  progress: (value: number) => unknown;
}

/**
 * Synchronizes a GSAP timeline deterministically to a Remotion frame index.
 */
export function syncGsapToFrame(
  timeline: ScrubbableTimeline,
  frame: number,
  totalFrames: number,
): number {
  const safeTotal = Math.max(1, totalFrames);
  const clamped = Math.min(Math.max(frame / safeTotal, 0), 1);
  timeline.progress(clamped);
  return clamped;
}
