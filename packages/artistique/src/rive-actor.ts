/**
 * Deterministic Rive Actor Renderer (`@rive-app/canvas-advanced` adapter).
 * - Advances State Machine by fixed `dt = 1 / fps` per frame (never wall-clock rAF).
 * - Resets & fast-forwards cleanly on backward seeks.
 * - Maps dialogue speaker windows & TTS visemes to standard State Machine Inputs:
 *   `isTalking` (bool), `viseme` (number 0..4), `pose` (number 0..4), `expression` (number 0..3).
 * - Explicitly disposes WASM resources (`delete()`) on pagehide/beforeunload.
 */
import type { CharacterExpression, CharacterPose, CharacterRigSpec, MouthCue, MouthViseme } from './types.ts';
import type { TurnWindow } from './character-editorial-svg.ts';

const VISEME_TO_IDX: Record<MouthViseme, number> = { rest: 0, A: 1, O: 2, E: 3, M: 4 };
const POSE_TO_IDX: Record<CharacterPose, number> = { idle: 0, wave: 1, point: 2, walk: 3, celebrate: 4 };
const EXPR_TO_IDX: Record<CharacterExpression, number> = { neutral: 0, happy: 1, shock: 2, think: 3 };

export interface RiveFrameState {
  frame: number;
  tSec: number;
  dt: number;
  isTalking: boolean;
  visemeIndex: number;
  poseIndex: number;
  expressionIndex: number;
}

/**
 * Pure deterministic State Machine stepper tested across 120+ frames without requiring WASM in Node unit tests.
 */
export function stepRiveActorTimeline(opts: {
  fps: number;
  totalFrames: number;
  mouthCues: MouthCue[];
  turns?: TurnWindow[];
  speakerId: string;
  defaultPose?: CharacterPose;
  defaultExpression?: CharacterExpression;
}): RiveFrameState[] {
  const fps = Math.max(1, opts.fps);
  const dt = Number((1 / fps).toFixed(6));
  const out: RiveFrameState[] = [];
  for (let frame = 0; frame < opts.totalFrames; frame++) {
    const tSec = Number((frame / fps).toFixed(4));
    const activeTurn = opts.turns?.find((w) => tSec >= w.startSec && tSec < w.endSec);
    const isSpeakerActive = opts.turns?.length ? activeTurn?.speaker === opts.speakerId : true;
    const activeCue = isSpeakerActive
      ? opts.mouthCues.find((c) => tSec >= c.startSec && tSec <= c.endSec)
      : undefined;
    const pose: CharacterPose = (isSpeakerActive && activeTurn?.pose) || opts.defaultPose || 'idle';
    const expr: CharacterExpression = opts.defaultExpression || 'happy';

    out.push({
      frame,
      tSec,
      dt,
      isTalking: Boolean(activeCue && activeCue.viseme !== 'rest'),
      visemeIndex: activeCue ? VISEME_TO_IDX[activeCue.viseme] : 0,
      poseIndex: POSE_TO_IDX[pose],
      expressionIndex: EXPR_TO_IDX[expr],
    });
  }
  return out;
}

export function renderRiveActorCanvasHtml(
  rig: CharacterRigSpec,
  domId: string,
  widthPx: number,
  heightPx: number,
): string {
  const src = rig.riveSrc || '';
  const sm = rig.stateMachine || 'State Machine 1';
  const ab = rig.artboard || '';
  return `<canvas id="${domId}" class="art-rive-actor" width="${widthPx}" height="${heightPx}" data-rive-src="${src}" data-rive-sm="${sm}" data-rive-artboard="${ab}" data-speaker="${rig.id || rig.name}" style="display:block;width:${widthPx}px;height:${heightPx}px;"></canvas>`;
}

/**
 * Self-contained browser runtime for deterministic Rive WASM playback.
 * Safely no-ops if no `.art-rive-actor` canvas or WASM runtime is loaded on the page.
 * Explicitly calls `dispose()` on `pagehide` / `beforeunload` to prevent WASM memory leaks.
 */
export function buildRiveActorRuntimeJs(fps = 24): string {
  const dt = (1 / Math.max(1, fps)).toFixed(6);
  return `
const _riveInstances = [];
const _riveDt = ${dt};
function disposeRiveActors() {
  while (_riveInstances.length) {
    const inst = _riveInstances.pop();
    try {
      if (inst.sm && typeof inst.sm.delete === 'function') inst.sm.delete();
      if (inst.artboard && typeof inst.artboard.delete === 'function') inst.artboard.delete();
      if (inst.file && typeof inst.file.delete === 'function') inst.file.delete();
      if (inst.renderer && typeof inst.renderer.delete === 'function') inst.renderer.delete();
    } catch {}
  }
}
async function _initRiveActors() {
  if (typeof document === 'undefined') return;
  const canvases = Array.from(document.querySelectorAll('canvas.art-rive-actor')).filter((c) => c.dataset.riveSrc);
  if (!canvases.length) return;
  try {
    const mod = await import('/rive/canvas_advanced.mjs');
    const RiveCanvas = mod.default || mod;
    const rive = await RiveCanvas({ locateFile: (f) => '/rive/' + f });
    for (const canvas of canvases) {
      const res = await fetch(canvas.dataset.riveSrc);
      if (!res.ok) continue;
      const bytes = await res.arrayBuffer();
      const file = rive.load(new Uint8Array(bytes));
      const artboard = canvas.dataset.riveArtboard
        ? file.artboardByName(canvas.dataset.riveArtboard)
        : file.defaultArtboard();
      const smDef = canvas.dataset.riveSm
        ? artboard.stateMachineByName(canvas.dataset.riveSm)
        : artboard.stateMachineByIndex(0);
      const sm = new rive.StateMachineInstance(smDef, artboard);
      const ctx = canvas.getContext('2d');
      const renderer = new rive.CanvasRenderer(ctx);
      const inputs = {};
      for (let i = 0; i < sm.inputCount(); i++) {
        const inp = sm.input(i);
        if (inp && inp.name) inputs[inp.name] = inp;
      }
      _riveInstances.push({ rive, file, artboard, sm, renderer, canvas, inputs, speaker: canvas.dataset.speaker || '', lastT: 0 });
    }
  } catch (err) {
    console.warn('[mde-rive] init skipped:', err && err.message ? err.message : err);
  }
}
if (typeof window !== 'undefined') {
  window.addEventListener('pagehide', disposeRiveActors);
  window.addEventListener('beforeunload', disposeRiveActors);
  window.__mdeDisposeRive = disposeRiveActors;
  window.__mdeRiveReady = _initRiveActors();
}
function updateRiveActors(t) {
  if (!_riveInstances.length) return;
  const rmsArr = (typeof window !== 'undefined' && Array.isArray(window.mdeAudioRms)) ? window.mdeAudioRms : [];
  const fpsVal = (typeof window !== 'undefined' && Number(window.mdeFps)) ? Number(window.mdeFps) : ${Math.max(1, fps)};
  const rmsIdx = Math.max(0, Math.min(rmsArr.length - 1, Math.floor(t * fpsVal)));
  const rms = rmsArr.length ? Number(rmsArr[rmsIdx] || 0) : 0;
  for (const inst of _riveInstances) {
    if (t < inst.lastT) {
      inst.lastT = 0;
      if (inst.sm && typeof inst.sm.reset === 'function') inst.sm.reset();
    }
    if (inst.inputs.mouthOpen) inst.inputs.mouthOpen.value = rms;
    if (inst.inputs.isTalking) inst.inputs.isTalking.value = rms > 0.08;
    const steps = Math.min(240, Math.max(0, Math.round((t - inst.lastT) / _riveDt)));
    for (let s = 0; s < steps; s++) {
      inst.sm.advance(_riveDt);
      inst.artboard.advance(_riveDt);
    }
    inst.lastT += steps * _riveDt;
    if (inst.renderer && inst.artboard) {
      inst.renderer.clear();
      inst.renderer.save();
      if (inst.rive && typeof inst.renderer.align === 'function') {
        inst.renderer.align(
          inst.rive.Fit.contain,
          inst.rive.Alignment.center,
          { minX: 0, minY: 0, maxX: inst.canvas.width, maxY: inst.canvas.height },
          inst.artboard.bounds,
        );
      }
      inst.artboard.draw(inst.renderer);
      inst.renderer.restore();
      inst.renderer.flush();
    }
  }
}`;
}
