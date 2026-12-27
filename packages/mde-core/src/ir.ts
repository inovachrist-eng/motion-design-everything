import type { Shape, TextItem } from './layout.ts';
import type { Register } from './schema.ts';
import type { IrStation, IrTransition } from './staging.ts';
import type { Fps, Tick } from './ticks.ts';

export interface Rect { x: number; y: number; w: number; h: number }
export interface CameraPose { cx: number; cy: number; zoom: number }
export type Easing = 'hold' | 'linear' | 'smooth' | 'snappy';
/** Sorted keys; the value at a tick depends on nothing but that tick. */
export interface TrackKey<T> { at: Tick; value: T; ease: Easing }
export type Track<T> = TrackKey<T>[];

export interface IrObject {
  key: string;
  kind: string;
  register: Register;
  owner: string;
  sceneKey: string;
  life: { enter: Tick; settled: Tick; exitStart: Tick; exit: Tick };
  lifecycle: 'ephemeral' | 'morph-carrier' | 'act-anchor';
  exitMotion: string | null;
  place: string;
  z: number;
  box: Track<Rect>;
  opacity: Track<number>;
  slots: Record<string, Rect>;
  slotEnter: Record<string, Tick>;
  texts: TextItem[];
  shapes: Shape[];
  /** Left edge of its station, in stage pixels. */
  originX: number;
  /** Drawn over a full-frame photo or clip. */
  onMedia: boolean;
  props: Record<string, unknown>;
}

export interface IrMagicMove { sharedKey: string; from: string; to: string; start: Tick; end: Tick; fromRect: Rect; toRect: Rect; path: Track<Rect>; content: { type: 'text'; fromId: string; toId: string } | { type: 'media' } }
export interface IrResource { id: string; type: 'video' | 'rive' | 'scene3d'; owner: string; acquire: Tick; release: Tick }
export interface IrSegment { index: number; startFrame: number; endFrame: number; fingerprint: string }
export interface IrCameraMove { beatKey: string; sceneKey: string; mode: string; subject: string; start: Tick; end: Tick; motivated: boolean }

export interface IrBeat { key: string; sceneKey: string; function: string; start: Tick; end: Tick; framing: string; subject: string }
export interface IrScene { key: string; idea: string; start: Tick; end: Tick; beats: IrBeat[] }

export interface IrSequence {
  key: string;
  actKey: string;
  start: Tick;
  end: Tick;
  scenes: IrScene[];
  objects: IrObject[];
  camera: Track<CameraPose>;
  cameraMoves: IrCameraMove[];
  moves: IrMagicMove[];
  /** Empty in the flat look. */
  stations: IrStation[];
  transitions: IrTransition[];
  /** A sheet closes this sequence, or opens it, so that a chapter never starts on a bare cut. */
  curtain: { in: boolean; out: boolean };
  segments: IrSegment[];
}

export interface IrProject {
  schema: 'mde/v8-ir';
  title: string;
  look: 'flat' | 'depth';
  profile: string;
  fps: Fps;
  width: 1920;
  height: 1080;
  totalTicks: Tick;
  /** "estimate" until the browser probe of lot 2 measures the real fonts. */
  measuredBy: 'estimate' | 'browser';
  sequences: IrSequence[];
  resources: IrResource[];
}

const EASE: Record<Easing, (p: number) => number> = {
  hold: () => 0,
  linear: (p) => p,
  smooth: (p) => p * p * (3 - 2 * p),
  snappy: (p) => 1 - (1 - p) ** 4,
};

/** Pure evaluation of a numeric or numeric-record track. */
export function evalTrack<T extends number | object>(track: Track<T>, at: Tick): T {
  const first = track[0];
  if (!first) throw new Error('Empty track');
  let i = 0;
  while (i + 1 < track.length && track[i + 1]!.at <= at) i++;
  const a = track[i]!;
  const b = track[i + 1];
  if (!b || at <= a.at) return a.value;
  const p = EASE[b.ease]((at - a.at) / (b.at - a.at));
  const mix = (x: number, y: number) => x + (y - x) * p;
  if (typeof a.value === 'number') return mix(a.value, b.value as number) as T;
  const from = a.value as Record<string, number>;
  const to = b.value as Record<string, number>;
  return Object.fromEntries(Object.keys(from).map((k) => [k, mix(from[k]!, to[k]!)])) as T;
}
