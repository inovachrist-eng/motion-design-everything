/** Integer time base: every supported frame rate and 48 kHz audio divide it exactly. */
export type Tick = number;
export const TICKS_PER_SEC = 240_000;

export interface Fps { num: number; den: number }

const FPS: Record<string, Fps> = {
  '23.976': { num: 24000, den: 1001 }, '24': { num: 24, den: 1 }, '25': { num: 25, den: 1 },
  '29.97': { num: 30000, den: 1001 }, '30': { num: 30, den: 1 }, '60': { num: 60, den: 1 },
};
export const SUPPORTED_FPS = Object.keys(FPS).map(Number);

export function toTick(value: number): Tick {
  if (!Number.isSafeInteger(value)) throw new RangeError(`Tick must be a safe integer, got ${value}`);
  return value;
}

export function fpsOf(value: number): Fps {
  const fps = FPS[String(value)];
  if (!fps) throw new RangeError(`Unsupported frame rate ${value}`);
  return fps;
}

export const ticksPerFrame = (fps: Fps): Tick => toTick((TICKS_PER_SEC * fps.den) / fps.num);
export const frameToTick = (frame: number, fps: Fps): Tick => toTick(frame * ticksPerFrame(fps));
export const nearestFrame = (tick: Tick, fps: Fps): number => Math.round(tick / ticksPerFrame(fps));
export const snap = (tick: Tick, fps: Fps): Tick => frameToTick(nearestFrame(tick, fps), fps);
export const secToTick = (sec: number): Tick => toTick(Math.round(sec * TICKS_PER_SEC));
/** For messages only: seconds never flow back into the timeline. */
export const tickToSec = (tick: Tick): number => Number((tick / TICKS_PER_SEC).toFixed(3));

/** Returns null when a sample does not last a whole number of ticks (44.1 kHz). */
export function ticksPerSample(sampleRate: number): number | null {
  const t = TICKS_PER_SEC / sampleRate;
  return Number.isInteger(t) ? t : null;
}
