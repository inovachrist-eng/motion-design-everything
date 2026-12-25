export type EasingName = 'linear' | 'easeIn' | 'easeOut' | 'easeInOut' | 'backOut';

export interface Keyframe {
  time?: number;
  frame?: number;
  value: number;
  easing?: EasingName;
}

export type AnimatableProperty =
  | 'opacity'
  | 'x'
  | 'y'
  | 'scale'
  | 'rotate'
  | 'rotateX'
  | 'rotateY'
  | 'widthPct';

export interface PropertyAnimation {
  property: AnimatableProperty;
  keyframes: Keyframe[];
}

export interface TimelineTrack {
  target: string;
  startTime?: number;
  endTime?: number;
  startFrame?: number;
  endFrame?: number;
  animations: PropertyAnimation[];
}

export interface TimelineMarker {
  id: string;
  time: number;
  label?: string;
  source: 'measured' | 'estimated' | 'manual';
}

export interface TimelineSpec {
  duration?: number;
  durationFrames?: number;
  fps?: number;
  tracks: TimelineTrack[];
  markers?: TimelineMarker[];
}

export function frameToSec(frame: number, fps = 30): number {
  return Number((frame / Math.max(1, fps)).toFixed(4));
}

export function secToFrame(sec: number, fps = 30): number {
  return Math.round(sec * Math.max(1, fps));
}

export function normalizeTimeline(timeline: TimelineSpec): Required<Pick<TimelineSpec, 'duration' | 'fps'>> & TimelineSpec {
  const fps = timeline.fps ?? 30;
  const duration =
    timeline.duration ?? (timeline.durationFrames !== undefined ? frameToSec(timeline.durationFrames, fps) : 8);
  const tracks: TimelineTrack[] = timeline.tracks.map((tr) => ({
    ...tr,
    startTime: tr.startTime ?? (tr.startFrame !== undefined ? frameToSec(tr.startFrame, fps) : 0),
    endTime: tr.endTime ?? (tr.endFrame !== undefined ? frameToSec(tr.endFrame, fps) : duration),
    animations: tr.animations.map((anim) => ({
      ...anim,
      keyframes: anim.keyframes.map((kf) => ({
        ...kf,
        time: kf.time ?? (kf.frame !== undefined ? frameToSec(kf.frame, fps) : 0),
      })),
    })),
  }));
  return { ...timeline, fps, duration, tracks };
}

export interface AudioSegmentEvent {
  time: number;
  target: string;
  action: 'animate-in' | 'animate-out' | 'highlight' | 'set';
  property?: AnimatableProperty;
  value?: number;
  duration?: number;
}

export interface AudioSegment {
  id: string;
  start: number;
  end: number;
  text: string;
  events?: AudioSegmentEvent[];
}

export interface SceneAudioSpec {
  voice?: string;
  source?: 'measured' | 'estimated';
  segments?: AudioSegment[];
}

export interface EvaluatedTargetState {
  visible: boolean;
  props: Record<string, number>;
}

export function applyEasing(t: number, easing: EasingName = 'linear'): number {
  const x = Math.max(0, Math.min(1, t));
  switch (easing) {
    case 'easeIn':
      return x * x * x;
    case 'easeOut':
      return 1 - (1 - x) ** 3;
    case 'easeInOut':
      return x < 0.5 ? 4 * x * x * x : 1 - (-2 * x + 2) ** 3 / 2;
    case 'backOut': {
      const c1 = 1.70158;
      const c3 = c1 + 1;
      return 1 + c3 * (x - 1) ** 3 + c1 * (x - 1) ** 2;
    }
    case 'linear':
    default:
      return x;
  }
}

/**
 * Pure deterministic keyframe interpolation at any timestamp `timeSec`.
 */
export function interpolateKeyframes(keyframes: Keyframe[], timeSec: number): number {
  if (!keyframes.length) return 0;
  const sorted = keyframes
    .map((k) => ({ ...k, t: k.time ?? 0 }))
    .sort((a, b) => a.t - b.t);
  if (timeSec <= sorted[0].t) return sorted[0].value;
  if (timeSec >= sorted[sorted.length - 1].t) return sorted[sorted.length - 1].value;

  for (let i = 0; i < sorted.length - 1; i++) {
    const k0 = sorted[i];
    const k1 = sorted[i + 1];
    if (timeSec >= k0.t && timeSec <= k1.t) {
      const span = Math.max(1e-6, k1.t - k0.t);
      const progress = applyEasing((timeSec - k0.t) / span, k1.easing || k0.easing || 'linear');
      return k0.value + (k1.value - k0.value) * progress;
    }
  }
  return sorted[sorted.length - 1].value;
}

/**
 * Evaluates every track in a TimelineSpec deterministically at `timeSec`.
 */
export function evaluateTimelineAt(
  rawTimeline: TimelineSpec,
  timeSec: number,
): Record<string, EvaluatedTargetState> {
  const timeline = normalizeTimeline(rawTimeline);
  const out: Record<string, EvaluatedTargetState> = {};
  for (const track of timeline.tracks) {
    const start = track.startTime ?? 0;
    const end = track.endTime ?? timeline.duration;
    const visible = timeSec >= start && timeSec <= end;
    const props: Record<string, number> = {};
    for (const anim of track.animations) {
      props[anim.property] = Number(interpolateKeyframes(anim.keyframes, timeSec).toFixed(4));
    }
    out[track.target] = { visible, props };
  }
  return out;
}

export function moveTrack(timeline: TimelineSpec, target: string, deltaSec: number): TimelineSpec {
  const next = structuredClone(timeline);
  for (const track of next.tracks) {
    if (track.target !== target) continue;
    if (track.startTime !== undefined) track.startTime = Math.max(0, Number((track.startTime + deltaSec).toFixed(3)));
    if (track.endTime !== undefined) track.endTime = Math.max(0, Number((track.endTime + deltaSec).toFixed(3)));
    for (const anim of track.animations) {
      for (const kf of anim.keyframes) {
        kf.time = Math.max(0, Number(((kf.time ?? 0) + deltaSec).toFixed(3)));
      }
    }
  }
  return next;
}

export function upsertKeyframe(
  timeline: TimelineSpec,
  target: string,
  property: AnimatableProperty,
  keyframe: Keyframe,
): TimelineSpec {
  const next = structuredClone(timeline);
  let track = next.tracks.find((t) => t.target === target);
  if (!track) {
    track = { target, animations: [] };
    next.tracks.push(track);
  }
  let anim = track.animations.find((a) => a.property === property);
  if (!anim) {
    anim = { property, keyframes: [] };
    track.animations.push(anim);
  }
  const kfTime = keyframe.time ?? 0;
  const existingIdx = anim.keyframes.findIndex((k) => Math.abs((k.time ?? 0) - kfTime) < 1e-4);
  if (existingIdx >= 0) {
    anim.keyframes[existingIdx] = keyframe;
  } else {
    anim.keyframes.push(keyframe);
  }
  anim.keyframes.sort((a, b) => (a.time ?? 0) - (b.time ?? 0));
  return next;
}

/**
 * Compiles narration `audio.segments[].events[]` into deterministic TimelineTrack animations and markers.
 */
export function compileAudioEventsToTracks(
  audioSpec?: SceneAudioSpec,
): { tracks: TimelineTrack[]; markers: TimelineMarker[] } {
  const tracks: TimelineTrack[] = [];
  const markers: TimelineMarker[] = [];
  if (!audioSpec?.segments?.length) return { tracks, markers };

  const source = audioSpec.source || 'estimated';
  for (const seg of audioSpec.segments) {
    markers.push({ id: seg.id, time: seg.start, label: seg.text, source });
    for (const ev of seg.events || []) {
      const t0 = ev.time;
      const d = ev.duration ?? 0.5;
      if (ev.action === 'animate-in') {
        tracks.push({
          target: ev.target,
          animations: [
            {
              property: 'opacity',
              keyframes: [
                { time: Math.max(0, t0 - 0.01), value: 0 },
                { time: t0 + d, value: 1, easing: 'easeOut' },
              ],
            },
            {
              property: 'y',
              keyframes: [
                { time: Math.max(0, t0 - 0.01), value: 28 },
                { time: t0 + d, value: 0, easing: 'easeOut' },
              ],
            },
          ],
        });
      } else if (ev.action === 'animate-out') {
        tracks.push({
          target: ev.target,
          animations: [
            {
              property: 'opacity',
              keyframes: [
                { time: t0, value: 1 },
                { time: t0 + d, value: 0, easing: 'easeIn' },
              ],
            },
          ],
        });
      } else if (ev.action === 'highlight') {
        tracks.push({
          target: ev.target,
          animations: [
            {
              property: 'scale',
              keyframes: [
                { time: t0, value: 1 },
                { time: t0 + d / 2, value: 1.06, easing: 'easeOut' },
                { time: t0 + d, value: 1, easing: 'easeInOut' },
              ],
            },
          ],
        });
      } else if (ev.action === 'set' && ev.property && ev.value !== undefined) {
        tracks.push({
          target: ev.target,
          animations: [
            {
              property: ev.property,
              keyframes: [{ time: t0, value: ev.value }],
            },
          ],
        });
      }
    }
  }
  return { tracks, markers };
}

export function buildBrowserTimelineRuntimeJs(): string {
  return `
function applyEasing(t, easing) {
  const x = Math.max(0, Math.min(1, t));
  if (easing === 'easeIn') return x * x * x;
  if (easing === 'easeOut') return 1 - Math.pow(1 - x, 3);
  if (easing === 'easeInOut') return x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2;
  if (easing === 'backOut') { const c1 = 1.70158, c3 = c1 + 1; return 1 + c3 * Math.pow(x - 1, 3) + c1 * Math.pow(x - 1, 2); }
  return x;
}
function interp(kfs, t) {
  if (!kfs || !kfs.length) return 0;
  const s = kfs.slice().sort((a, b) => a.time - b.time);
  if (t <= s[0].time) return s[0].value;
  if (t >= s[s.length - 1].time) return s[s.length - 1].value;
  for (let i = 0; i < s.length - 1; i++) {
    if (t >= s[i].time && t <= s[i + 1].time) {
      const span = Math.max(1e-6, s[i + 1].time - s[i].time);
      const p = applyEasing((t - s[i].time) / span, s[i + 1].easing || s[i].easing || 'linear');
      return s[i].value + (s[i + 1].value - s[i].value) * p;
    }
  }
  return s[s.length - 1].value;
}
function applyTimelineToDom(timeline, t) {
  for (const track of (timeline.tracks || [])) {
    const el = document.querySelector('[data-node-id="' + track.target + '"]');
    if (!el) continue;
    const start = track.startTime ?? 0;
    const end = track.endTime ?? timeline.duration;
    const visible = t >= start && t <= end;
    el.style.visibility = visible ? 'visible' : 'hidden';
    let tx = Number(el.dataset.baseX || 0);
    let ty = Number(el.dataset.baseY || 0);
    let sc = Number(el.dataset.baseScale || 1);
    let rot = Number(el.dataset.baseRotate || 0);
    let rx = Number(el.dataset.baseRotateX || 0);
    let ry = Number(el.dataset.baseRotateY || 0);
    for (const anim of (track.animations || [])) {
      const v = interp(anim.keyframes, t);
      if (anim.property === 'opacity') el.style.opacity = String(v);
      else if (anim.property === 'x') tx = v;
      else if (anim.property === 'y') ty = v;
      else if (anim.property === 'scale') sc = v;
      else if (anim.property === 'rotate') rot = v;
      else if (anim.property === 'rotateX') rx = v;
      else if (anim.property === 'rotateY') ry = v;
      else if (anim.property === 'widthPct') el.style.width = v + '%';
    }
    el.style.transform = 'translate3d(' + tx + 'px,' + ty + 'px,0) scale(' + sc + ') rotate(' + rot + 'deg) rotateX(' + rx + 'deg) rotateY(' + ry + 'deg)';
  }
}`;
}
