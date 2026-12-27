/**
 * Staging of the "mde/v9" look: each idea stands in its own set, and the way we pass from one set to the
 * next says something. Pure and deterministic; an author may impose a mood or a transition, never a coordinate.
 */
import type { CameraPose } from './ir.ts';
import type { Tick } from './ticks.ts';

export const MOODS = ['paper', 'night', 'accent'] as const;
export type Mood = (typeof MOODS)[number];
export const TRANSITIONS = ['slide', 'rise', 'dive', 'card', 'doors', 'window', 'sheet', 'page'] as const;
export type TransitionStyle = (typeof TRANSITIONS)[number];

/** One spot of the stage and what it is dressed with. */
export interface IrStation { originX: number; mood: Mood; decor: string | null; /** A full-frame picture holds it. */ full: boolean; start: Tick; end: Tick; index: number }
export interface IrTransition { style: TransitionStyle; from: number; to: number; start: Tick; end: Tick; /** Where the camera was on the set we leave. */ pose: CameraPose }

const MOOD_OF: Record<string, Mood[]> = {
  rupture: ['accent', 'night'], figure: ['night', 'paper'], question: ['night', 'accent'], testimony: ['paper', 'night'],
  mechanism: ['paper', 'night'], comparison: ['paper', 'night'], trend: ['night', 'paper'],
};
/** The first mood that suits the idea without becoming a third in a row. */
export function chooseMood(fn: string, before: Mood[]): Mood {
  const suited = MOOD_OF[fn] ?? ['paper', 'night'];
  return suited.find((m) => before.at(-1) !== m || before.at(-2) !== m) ?? suited[0]!;
}

/**
 * What each passage tells: a rupture opens the picture in two, a mechanism goes deeper into the subject,
 * a place opens like a window, a chronology turns a page.
 */
export function chooseTransition(o: { fn: string; kinds: string[]; toFull: boolean; fromFull: boolean }, before: TransitionStyle[]): TransitionStyle {
  const suited: TransitionStyle[] = o.kinds.includes('timeline') ? ['page', 'slide', 'rise']
    : o.fn === 'rupture' ? ['doors', 'sheet', 'dive']
      : o.toFull ? ['window', 'dive', 'rise', 'sheet']
        : o.fromFull ? ['card', 'page', 'sheet', 'rise']
          : o.fn === 'mechanism' ? ['dive', 'slide', 'rise', 'page']
            : o.fn === 'figure' || o.fn === 'trend' ? ['rise', 'sheet', 'dive', 'card']
              : ['slide', 'page', 'dive', 'sheet', 'card'];
  const uses = (s: TransitionStyle) => before.filter((x) => x === s).length;
  const free = suited.filter((s) => !before.slice(-2).includes(s));
  return [...(free.length ? free : suited)].sort((a, b) => uses(a) - uses(b) || suited.indexOf(a) - suited.indexOf(b))[0]!;
}
