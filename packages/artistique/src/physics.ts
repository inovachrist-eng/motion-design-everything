/**
 * Deterministic physics, perceptual color mixing (OKLab), and seeded noise primitives
 * for @motion-studio/artistique (adapted conceptually from genmotion & ft-motion).
 * Zero dependencies, pure functions of time/seed for frame-exact rendering.
 */
import type { MotionBlurMode, MotionVerb } from './types.ts';

export interface SpringConfig {
  /** Spring stiffness (default: 180) */
  stiffness?: number;
  /** Damping coefficient (default: 24) */
  damping?: number;
  /** Mass (default: 1) */
  mass?: number;
}

export interface MotionVerbMeta {
  id: MotionVerb;
  description: string;
  spring?: SpringConfig;
}

export const MOTION_VERBS: MotionVerbMeta[] = [
  { id: 'reveal', description: 'Clean progressive reveal synchronized to scene time.' },
  { id: 'spring-pop', description: 'Organic damped spring pop on cards.', spring: { stiffness: 180, damping: 16, mass: 1 } },
  { id: 'drift', description: 'Subtle deterministic seeded micro-drift for living stillness.' },
  { id: 'focus', description: 'Perceptual OKLab border accent sweep focusing the active card.' },
  { id: 'snap', description: 'Crisp high-stiffness spring snap entrance.', spring: { stiffness: 340, damping: 28, mass: 1 } },
  { id: 'trace', description: 'Progressive line/stroke accent progress cue.' },
  { id: 'orbit', description: 'Slow harmonic orbital micro-motion for showcase cards.' },
  { id: 'counter', description: 'Monotonic progress variable suitable for metric rollups.' },
  { id: 'glide', description: 'Overdamped silky settle transition.', spring: { stiffness: 90, damping: 22, mass: 1 } },
  { id: 'hold', description: 'Static no-op hold (zero extra per-frame transforms).' },
];

/**
 * Analytically solves a damped harmonic oscillator moving from 0 to 1 at time t >= 0.
 * Handles underdamped, critically damped, and overdamped regimes deterministically.
 */
export function solveSpring(tSec: number, config: SpringConfig = {}): number {
  if (tSec <= 0) return 0;
  const k = Math.max(0.001, config.stiffness ?? 180);
  const c = Math.max(0, config.damping ?? 24);
  const m = Math.max(0.001, config.mass ?? 1);

  const w0 = Math.sqrt(k / m);
  const zeta = c / (2 * Math.sqrt(k * m));

  if (zeta < 1) {
    // Underdamped
    const wd = w0 * Math.sqrt(1 - zeta * zeta);
    const env = Math.exp(-zeta * w0 * tSec);
    return 1 - env * (Math.cos(wd * tSec) + ((zeta * w0) / wd) * Math.sin(wd * tSec));
  }
  if (Math.abs(zeta - 1) < 1e-6) {
    // Critically damped
    const env = Math.exp(-w0 * tSec);
    return 1 - env * (1 + w0 * tSec);
  }
  // Overdamped
  const sq = Math.sqrt(zeta * zeta - 1);
  const r1 = -w0 * (zeta - sq);
  const r2 = -w0 * (zeta + sq);
  const c2 = -r1 / (r2 - r1);
  const c1 = 1 - c2;
  return 1 - (c1 * Math.exp(r1 * tSec) + c2 * Math.exp(r2 * tSec));
}

function clamp01(x: number): number {
  return x < 0 ? 0 : x > 1 ? 1 : x;
}

function parseHexRgb(hex: string): [number, number, number] {
  const clean = hex.trim().replace(/^#/, '');
  const full =
    clean.length === 3
      ? clean[0] + clean[0] + clean[1] + clean[1] + clean[2] + clean[2]
      : clean.padEnd(6, '0').slice(0, 6);
  const n = parseInt(full, 16);
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}

function toHexByte(v: number): string {
  return Math.round(clamp01(v) * 255)
    .toString(16)
    .padStart(2, '0');
}

function srgbToLinear(c: number): number {
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}

function linearToSrgb(c: number): number {
  const v = clamp01(c);
  return v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055;
}

function linRgbToOklab(r: number, g: number, b: number): [number, number, number] {
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

function oklabToLinRgb(L: number, a: number, b: number): [number, number, number] {
  const l_ = L + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = L - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = L - 0.0894841775 * a - 1.291485548 * b;
  const l = l_ * l_ * l_;
  const m = m_ * m_ * m_;
  const s = s_ * s_ * s_;
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
}

/**
 * Perceptually interpolates between two `#RRGGBB` (or `#RGB`) hex colors in OKLab space.
 * Returns a lowercase `#rrggbb` string.
 */
export function mixOklabHex(hexA: string, hexB: string, t: number): string {
  const u = clamp01(t);
  const [ra, ga, ba] = parseHexRgb(hexA);
  const [rb, gb, bb] = parseHexRgb(hexB);
  const [La, aa, b_a] = linRgbToOklab(srgbToLinear(ra), srgbToLinear(ga), srgbToLinear(ba));
  const [Lb, ab, b_b] = linRgbToOklab(srgbToLinear(rb), srgbToLinear(gb), srgbToLinear(bb));
  const L = La + (Lb - La) * u;
  const a = aa + (ab - aa) * u;
  const b = b_a + (b_b - b_a) * u;
  const [lr, lg, lb] = oklabToLinRgb(L, a, b);
  return `#${toHexByte(linearToSrgb(lr))}${toHexByte(linearToSrgb(lg))}${toHexByte(linearToSrgb(lb))}`;
}

/**
 * Pure deterministic value noise in [0, 1) keyed by integer/float seed and coordinate x.
 */
export function seededNoise(seed: number, x: number): number {
  const s = Math.sin(seed * 12.9898 + x * 78.233) * 43758.5453123;
  return s - Math.floor(s);
}

/**
 * Emits a self-contained browser JS runtime providing mdeSolveSpring, mdeMixOklabHex,
 * mdeSeededNoise, and updateMotionVerb(t) for compiler.ts's window.seekTo(t) loop.
 * When verb is unset or 'hold', updateMotionVerb(t) is a fast no-op.
 */
export function buildPhysicsRuntimeJs(opts: {
  verb?: MotionVerb;
  accentHex: string;
  canvasHex: string;
  durationSec: number;
}): string {
  const verb = opts.verb ?? 'hold';
  const dur = Math.max(0.5, opts.durationSec);
  const accentHex = JSON.stringify(opts.accentHex || '#E85D22');
  const canvasHex = JSON.stringify(opts.canvasHex || '#FAF7F2');
  const verbLiteral = JSON.stringify(verb);

  return `
function mdeSolveSpring(tSec, cfg) {
  if (tSec <= 0) return 0;
  const k = Math.max(0.001, (cfg && cfg.stiffness) || 180);
  const c = Math.max(0, (cfg && cfg.damping) || 24);
  const m = Math.max(0.001, (cfg && cfg.mass) || 1);
  const w0 = Math.sqrt(k / m);
  const zeta = c / (2 * Math.sqrt(k * m));
  if (zeta < 1) {
    const wd = w0 * Math.sqrt(1 - zeta * zeta);
    const env = Math.exp(-zeta * w0 * tSec);
    return 1 - env * (Math.cos(wd * tSec) + ((zeta * w0) / wd) * Math.sin(wd * tSec));
  }
  if (Math.abs(zeta - 1) < 1e-6) {
    const env = Math.exp(-w0 * tSec);
    return 1 - env * (1 + w0 * tSec);
  }
  const sq = Math.sqrt(zeta * zeta - 1);
  const r1 = -w0 * (zeta - sq);
  const r2 = -w0 * (zeta + sq);
  const c2 = -r1 / (r2 - r1);
  const c1 = 1 - c2;
  return 1 - (c1 * Math.exp(r1 * tSec) + c2 * Math.exp(r2 * tSec));
}
function mdeClamp01(x) { return x < 0 ? 0 : x > 1 ? 1 : x; }
function mdeParseHex(hex) {
  const clean = String(hex || '#000000').trim().replace(/^#/, '');
  const full = clean.length === 3 ? clean[0]+clean[0]+clean[1]+clean[1]+clean[2]+clean[2] : clean.padEnd(6, '0').slice(0, 6);
  const n = parseInt(full, 16) || 0;
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}
function mdeToHexByte(v) { return Math.round(mdeClamp01(v) * 255).toString(16).padStart(2, '0'); }
function mdeSrgbToLin(c) { return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); }
function mdeLinToSrgb(c) { const v = mdeClamp01(c); return v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055; }
function mdeLinToOklab(r, g, b) {
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}
function mdeOklabToLin(L, a, b) {
  const l_ = L + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = L - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = L - 0.0894841775 * a - 1.291485548 * b;
  const l = l_ * l_ * l_, m = m_ * m_ * m_, s = s_ * s_ * s_;
  return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s];
}
function mdeMixOklabHex(a, b, t) {
  const u = mdeClamp01(t);
  const ra = mdeParseHex(a), rb = mdeParseHex(b);
  const la = mdeLinToOklab(mdeSrgbToLin(ra[0]), mdeSrgbToLin(ra[1]), mdeSrgbToLin(ra[2]));
  const lb = mdeLinToOklab(mdeSrgbToLin(rb[0]), mdeSrgbToLin(rb[1]), mdeSrgbToLin(rb[2]));
  const rgb = mdeOklabToLin(la[0] + (lb[0] - la[0]) * u, la[1] + (lb[1] - la[1]) * u, la[2] + (lb[2] - la[2]) * u);
  return '#' + mdeToHexByte(mdeLinToSrgb(rgb[0])) + mdeToHexByte(mdeLinToSrgb(rgb[1])) + mdeToHexByte(mdeLinToSrgb(rgb[2]));
}
function mdeSeededNoise(seed, x) {
  const s = Math.sin(seed * 12.9898 + x * 78.233) * 43758.5453123;
  return s - Math.floor(s);
}
const mdeVerb = ${verbLiteral};
const mdeAccentHex = ${accentHex};
const mdeCanvasHex = ${canvasHex};
const mdeVerbDur = ${dur.toFixed(4)};
function updateMotionVerb(t) {
  if (!mdeVerb || mdeVerb === 'hold') return;
  if (typeof window !== 'undefined' && window.mdeHasTargetedCues) return;
  const cards = document.querySelectorAll('.art-card');
  if (!cards.length) return;
  if (mdeVerb === 'spring-pop' || mdeVerb === 'snap' || mdeVerb === 'glide') {
    const cfg = mdeVerb === 'snap' ? { stiffness: 340, damping: 28, mass: 1 } : mdeVerb === 'glide' ? { stiffness: 90, damping: 22, mass: 1 } : { stiffness: 180, damping: 16, mass: 1 };
    cards.forEach((el, i) => {
      const s = mdeSolveSpring(t - 0.14 - i * 0.14, cfg);
      const scale = 0.94 + s * 0.06;
      const ty = (1 - s) * 14;
      el.style.setProperty('--mde-spring', s.toFixed(4));
      if (t > 0.1) el.style.transform = 'translate3d(0,' + ty.toFixed(2) + 'px,0) scale(' + scale.toFixed(4) + ')';
    });
    return;
  }
  if (mdeVerb === 'drift') {
    cards.forEach((el, i) => {
      const nx = (mdeSeededNoise(i + 1, 1.37) - 0.5) * 2;
      const dx = Math.sin(t * 0.9 + nx * 3.1) * 4;
      const dy = Math.cos(t * 0.7 + i * 1.4) * 3;
      el.style.transform = 'translate3d(' + dx.toFixed(2) + 'px,' + dy.toFixed(2) + 'px,0)';
    });
    return;
  }
  if (mdeVerb === 'focus') {
    const activeIdx = Math.floor((t / Math.max(1.2, mdeVerbDur / Math.max(1, cards.length)))) % cards.length;
    cards.forEach((el, i) => {
      const pulse = i === activeIdx ? 0.55 + 0.45 * Math.sin(t * 2.2) : 0;
      el.style.borderColor = mdeMixOklabHex(mdeCanvasHex, mdeAccentHex, pulse);
    });
    return;
  }
  if (mdeVerb === 'orbit') {
    cards.forEach((el, i) => {
      const ox = Math.cos(t * 0.8 + i * 1.57) * 5;
      const oy = Math.sin(t * 0.8 + i * 1.57) * 4;
      el.style.transform = 'translate3d(' + ox.toFixed(2) + 'px,' + oy.toFixed(2) + 'px,0)';
    });
    return;
  }
  if (mdeVerb === 'trace') {
    const p = mdeClamp01(t / Math.min(2.2, mdeVerbDur * 0.75));
    cards.forEach((el) => {
      el.style.setProperty('--mde-trace', p.toFixed(4));
      el.style.borderColor = mdeMixOklabHex(mdeCanvasHex, mdeAccentHex, p * 0.65);
    });
    return;
  }
  if (mdeVerb === 'counter') {
    const p = mdeSolveSpring(t - 0.1, { stiffness: 120, damping: 24, mass: 1 });
    cards.forEach((el) => el.style.setProperty('--mde-progress', mdeClamp01(p).toFixed(4)));
    return;
  }
  if (mdeVerb === 'reveal') {
    const p = mdeClamp01((t - 0.05) / 0.55);
    cards.forEach((el) => el.style.setProperty('--mde-reveal', p.toFixed(4)));
  }
}`;
}

export interface MotionBlurFlags {
  directional: boolean;
  ghosting: boolean;
  shader: boolean;
}

/**
 * Resolves a declarative `motionBlur` mode into concrete lightweight flags.
 * Defaults to all-false ('off') for full backwards compatibility.
 */
export function resolveMotionBlurFlags(
  mode: MotionBlurMode | undefined,
  ctx: { cameraMove?: string; motionVerb?: MotionVerb; layout?: string },
): MotionBlurFlags {
  if (!mode || mode === 'off') return { directional: false, ghosting: false, shader: false };
  if (mode === 'directional') return { directional: true, ghosting: false, shader: false };
  if (mode === 'ghosting') return { directional: false, ghosting: true, shader: false };
  if (mode === 'shader') return { directional: false, ghosting: false, shader: true };
  // 'auto': activate only where motion justifies it (0% cost on static cards)
  const isPan = Boolean(ctx.cameraMove && ctx.cameraMove.startsWith('pan-'));
  const isSpringVerb =
    ctx.motionVerb === 'snap' || ctx.motionVerb === 'spring-pop' || ctx.motionVerb === 'glide';
  const isGhostLayout =
    ctx.layout === 'flow-diagram' || ctx.layout === 'cycle-loop' || ctx.layout === 'spatial-3d';
  return {
    directional: isPan || isSpringVerb,
    ghosting: isGhostLayout,
    shader: isPan,
  };
}

/**
 * Computes deterministic instantaneous blur velocity (px) at time tSec.
 * Returns { vx: 0, vy: 0 } once motion settles (t <= 0 or t > 0.85s) for zero steady-state cost.
 */
export function computeDirectionalBlurVelocity(
  tSec: number,
  ctx: { cameraMove?: string; motionVerb?: MotionVerb },
): { vx: number; vy: number } {
  if (tSec <= 0 || tSec > 0.85) return { vx: 0, vy: 0 };
  let vx = 0;
  let vy = 0;
  if (ctx.cameraMove === 'pan-left' || ctx.cameraMove === 'pan-right') {
    vx = Math.max(0, 14 * Math.exp(-tSec * 6.5));
  } else if (ctx.cameraMove === 'pan-up' || ctx.cameraMove === 'pan-down') {
    vy = Math.max(0, 12 * Math.exp(-tSec * 6.5));
  }
  if (
    ctx.motionVerb === 'snap' ||
    ctx.motionVerb === 'spring-pop' ||
    ctx.motionVerb === 'glide'
  ) {
    const cfg: SpringConfig =
      ctx.motionVerb === 'snap'
        ? { stiffness: 340, damping: 28, mass: 1 }
        : ctx.motionVerb === 'glide'
          ? { stiffness: 90, damping: 22, mass: 1 }
          : { stiffness: 180, damping: 16, mass: 1 };
    const dt = 0.016;
    const deriv = Math.abs(solveSpring(tSec, cfg) - solveSpring(Math.max(0, tSec - dt), cfg)) / dt;
    vy += Math.min(14, deriv * 1.4);
  }
  return {
    vx: vx >= 0.35 ? Number(vx.toFixed(2)) : 0,
    vy: vy >= 0.35 ? Number(vy.toFixed(2)) : 0,
  };
}

/**
 * Emits a self-contained browser runtime for lightweight directional SVG blur
 * and WebGL shader blur direction (`window.__mdeBlurDir`).
 */
export function buildMotionBlurRuntimeJs(opts: {
  flags: MotionBlurFlags;
  cameraMove?: string;
  motionVerb?: MotionVerb;
}): string {
  const dirFlag = opts.flags.directional ? 'true' : 'false';
  const shaderFlag = opts.flags.shader ? 'true' : 'false';
  const cam = JSON.stringify(opts.cameraMove || '');
  const verb = JSON.stringify(opts.motionVerb || 'hold');
  return `
window.__mdeBlurDir = [0, 0];
const mdeBlurDirEnabled = ${dirFlag};
const mdeBlurShaderEnabled = ${shaderFlag};
const mdeBlurCam = ${cam};
const mdeBlurVerb = ${verb};
function updateMotionBlur(t) {
  if (!mdeBlurDirEnabled && !mdeBlurShaderEnabled) {
    window.__mdeBlurDir = [0, 0];
    return;
  }
  if (t <= 0 || t > 0.85) {
    window.__mdeBlurDir = [0, 0];
    if (mdeBlurDirEnabled) {
      const node = document.getElementById('mde-blur-node');
      if (node) node.setAttribute('stdDeviation', '0 0');
      const target = document.querySelector('.art-stage > .relative');
      if (target) target.style.filter = 'none';
    }
    return;
  }
  let vx = 0, vy = 0, sx = 0, sy = 0;
  if (mdeBlurCam === 'pan-left' || mdeBlurCam === 'pan-right') {
    vx = Math.max(0, 14 * Math.exp(-t * 6.5));
    const sign = mdeBlurCam === 'pan-left' ? 1 : -1;
    sx = Math.max(-0.025, Math.min(0.025, sign * vx * 0.0016));
  } else if (mdeBlurCam === 'pan-up' || mdeBlurCam === 'pan-down') {
    vy = Math.max(0, 12 * Math.exp(-t * 6.5));
    const sign = mdeBlurCam === 'pan-up' ? 1 : -1;
    sy = Math.max(-0.025, Math.min(0.025, sign * vy * 0.0016));
  }
  if (mdeBlurVerb === 'snap' || mdeBlurVerb === 'spring-pop' || mdeBlurVerb === 'glide') {
    const cfg = mdeBlurVerb === 'snap' ? { stiffness: 340, damping: 28, mass: 1 } : mdeBlurVerb === 'glide' ? { stiffness: 90, damping: 22, mass: 1 } : { stiffness: 180, damping: 16, mass: 1 };
    const dt = 0.016;
    const deriv = Math.abs(mdeSolveSpring(t, cfg) - mdeSolveSpring(Math.max(0, t - dt), cfg)) / dt;
    vy += Math.min(14, deriv * 1.4);
  }
  if (mdeBlurDirEnabled) {
    const node = document.getElementById('mde-blur-node');
    const target = document.querySelector('.art-stage > .relative');
    const active = vx >= 0.35 || vy >= 0.35;
    if (node) node.setAttribute('stdDeviation', active ? vx.toFixed(2) + ' ' + vy.toFixed(2) : '0 0');
    if (target) target.style.filter = active ? 'url(#mde-motion-blur)' : 'none';
  }
  window.__mdeBlurDir = mdeBlurShaderEnabled ? [sx, sy] : [0, 0];
}`;
}
