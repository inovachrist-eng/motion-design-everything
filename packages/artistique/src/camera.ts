import { applyEasing, frameToSec, type EasingName } from './timeline.ts';

export type CameraPreset = 'static' | 'kenburns' | 'orbit' | 'dolly-in' | 'whip-pan';

export interface CameraKeyframe {
  time?: number;
  frame?: number;
  x?: number;
  y?: number;
  zoom?: number;
  rotate?: number;
  rotateX?: number;
  rotateY?: number;
  easing?: EasingName;
}

export interface CameraRigSpec {
  preset?: CameraPreset;
  keyframes?: CameraKeyframe[];
  focusElementId?: string;
}

export interface CameraState {
  x: number;
  y: number;
  zoom: number;
  rotate: number;
  rotateX: number;
  rotateY: number;
}

const DEFAULT_CAM: CameraState = { x: 0, y: 0, zoom: 1, rotate: 0, rotateX: 0, rotateY: 0 };

export function evaluateCameraAt(
  rig: CameraRigSpec | undefined,
  timeSec: number,
  durationSec: number,
  fps = 30,
): CameraState {
  if (!rig) return { ...DEFAULT_CAM };
  const dur = Math.max(0.1, durationSec);
  const p = Math.max(0, Math.min(1, timeSec / dur));

  if (rig.keyframes?.length) {
    const kfs = rig.keyframes
      .map((k) => ({
        t: k.time ?? (k.frame !== undefined ? frameToSec(k.frame, fps) : 0),
        x: k.x ?? 0,
        y: k.y ?? 0,
        zoom: k.zoom ?? 1,
        rotate: k.rotate ?? 0,
        rotateX: k.rotateX ?? 0,
        rotateY: k.rotateY ?? 0,
        easing: k.easing ?? 'easeInOut',
      }))
      .sort((a, b) => a.t - b.t);

    if (timeSec <= kfs[0].t) {
      const k = kfs[0];
      return { x: k.x, y: k.y, zoom: k.zoom, rotate: k.rotate, rotateX: k.rotateX, rotateY: k.rotateY };
    }
    if (timeSec >= kfs[kfs.length - 1].t) {
      const k = kfs[kfs.length - 1];
      return { x: k.x, y: k.y, zoom: k.zoom, rotate: k.rotate, rotateX: k.rotateX, rotateY: k.rotateY };
    }
    for (let i = 0; i < kfs.length - 1; i++) {
      const a = kfs[i];
      const b = kfs[i + 1];
      if (timeSec >= a.t && timeSec <= b.t) {
        const e = applyEasing((timeSec - a.t) / Math.max(1e-6, b.t - a.t), b.easing);
        return {
          x: Number((a.x + (b.x - a.x) * e).toFixed(2)),
          y: Number((a.y + (b.y - a.y) * e).toFixed(2)),
          zoom: Number((a.zoom + (b.zoom - a.zoom) * e).toFixed(4)),
          rotate: Number((a.rotate + (b.rotate - a.rotate) * e).toFixed(2)),
          rotateX: Number((a.rotateX + (b.rotateX - a.rotateX) * e).toFixed(2)),
          rotateY: Number((a.rotateY + (b.rotateY - a.rotateY) * e).toFixed(2)),
        };
      }
    }
  }

  switch (rig.preset) {
    case 'dolly-in':
      return { ...DEFAULT_CAM, zoom: Number((1 + 0.08 * applyEasing(p, 'easeOut')).toFixed(4)) };
    case 'kenburns':
      return { ...DEFAULT_CAM, x: Number((-18 * p).toFixed(2)), zoom: Number((1.01 + 0.07 * p).toFixed(4)) };
    case 'orbit':
      return {
        ...DEFAULT_CAM,
        rotateY: Number((Math.sin(p * Math.PI) * 5).toFixed(2)),
        rotateX: Number((Math.cos(p * Math.PI) * 2).toFixed(2)),
        zoom: Number((1.02 + 0.03 * Math.sin(p * Math.PI)).toFixed(4)),
      };
    case 'whip-pan':
      return { ...DEFAULT_CAM, x: Number((-60 * applyEasing(p, 'easeInOut')).toFixed(2)) };
    case 'static':
    default:
      return { ...DEFAULT_CAM };
  }
}

export function buildCameraRuntimeJs(rig: CameraRigSpec | undefined, durationSec: number): string {
  if (!rig) return 'function updateCamera() {}';
  return `
const camRig = ${JSON.stringify(rig)};
const camDur = ${Math.max(0.1, durationSec).toFixed(4)};
function updateCamera(t) {
  const camEl = document.getElementById('mde-camera');
  if (!camEl) return;
  const p = Math.max(0, Math.min(1, t / camDur));
  let x = 0, y = 0, zoom = 1, rot = 0, rx = 0, ry = 0;
  if (camRig.preset === 'dolly-in') zoom = 1 + 0.08 * (1 - Math.pow(1 - p, 3));
  else if (camRig.preset === 'kenburns') { x = -18 * p; zoom = 1.01 + 0.07 * p; }
  else if (camRig.preset === 'orbit') { ry = Math.sin(p * Math.PI) * 5; rx = Math.cos(p * Math.PI) * 2; zoom = 1.02; }
  else if (camRig.preset === 'whip-pan') { x = -60 * p; }
  camEl.style.transform = 'translate3d(' + x.toFixed(1) + 'px,' + y.toFixed(1) + 'px,0) scale(' + zoom.toFixed(4) + ') rotate(' + rot.toFixed(2) + 'deg) rotateX(' + rx.toFixed(2) + 'deg) rotateY(' + ry.toFixed(2) + 'deg)';
}`;
}
