/**
 * MDE v7.1 True 3D Spatial World Engine (`spatial-world`).
 *
 * Replaces flat 2D slides with a SINGLE continuous WebGL1 3D volumetric world:
 * - C1-continuous Catmull-Rom 6-DOF camera spline (`eye`, `target`, `fovDeg`, `rollDeg`, `focusDist`, `aperture`)
 * - Automatic lateral camera bank (`dX/dt`), organic breathing, and audio-RMS micro-impulse
 * - Dynamic OKLab sky zenith / horizon / exponential fog blending across zones
 * - Infinite anti-aliased architectural perspective floor grid + radial 3D shockwaves
 * - Real lit 3D geometry primitives with normals, directional + Fresnel rim lighting + emissive pulse:
 *   `portal-arch` (3D Yen portal), `monolith-tower`, `balance-beam-3d`, `ribbon-curve-3d`, `audio-spectrum-3d`
 * - 420 volumetric 3D bokeh particles spanning the camera flight corridor
 * - Projected 4x4 perspective HUD (`photo-plate` & `kinetic-callout`) with Rack Focus DOF & SVG leader lines
 *
 * 100% pure deterministic function of `t` (safe for backward seeks & 24fps frame capture).
 */
import { pathToFileURL } from 'node:url';
import { registerLayout, type LayoutRenderContext } from './layout-registry.ts';
import { buildResolvedTokens, type ResolvedColorTokens } from './tokens-resolver.ts';
import { escHtml, formatFrenchTypography } from './typography.ts';
import type { ArtistiqueSceneSpec } from './types.ts';
import {
  ensureGeometryUvAtlasLocal,
  type ThreeBufferGeometryLike,
  type UvAtlasStats,
  type UvPreset,
} from '../../mde-web/src/uv-atlas/index.ts';

export type Vec3 = [number, number, number];
export type Mat4 = number[]; // Column-major 16-element matrix (matches WebGL)
export type SpatialEasing = 'quintSnap' | 'springCrisp' | 'springHeavy' | 'anticipateLaunch' | 'glide';

export interface SpatialCameraWaypoint {
  atSec: number;
  eye: Vec3;
  target: Vec3;
  fovDeg?: number;
  rollDeg?: number;
  focusDist?: number;
  aperture?: number;
  easing?: SpatialEasing;
}

export interface SpatialZoneSpec {
  key: string;
  kind: 'portal-chamber' | 'archive-shockwave' | 'tower-duel' | 'fulcrum-tilt' | 'summit-ascent' | 'acoustic-paradox' | string;
  startSec: number;
  endSec: number;
  fogHex: string;
  zenithHex: string;
  horizonHex: string;
  accentHex?: string;
}

export interface SpatialMeshSpec {
  key: string;
  type:
    | 'portal-arch'
    | 'monolith-tower'
    | 'balance-beam-3d'
    | 'ribbon-curve-3d'
    | 'audio-spectrum-3d'
    | 'torus-ring-3d'
    | 'circuit-loop-3d'
    | 'pyramid-3d'
    | 'diverging-bridge-3d'
    | 'chronicle-corridor-3d'
    | 'custom-mesh-3d';
  position: Vec3;
  enterSec: number;
  exitSec?: number;
  colorHex?: string;
  emissiveHex?: string;
  textureSrc?: string;
  videoSrc?: string;
  autoUv?: boolean;
  uvPreset?: UvPreset;
  customMesh?: {
    positions: number[];
    indices?: number[];
    normals?: number[];
    uvs?: number[];
  };
  uvAtlasStats?: UvAtlasStats;
  // monolith-tower
  width?: number;
  depth?: number;
  height?: number;
  dropFromY?: number;
  easing?: SpatialEasing;
  // balance-beam-3d
  beamLength?: number;
  tiltDeg?: number;
  // ribbon-curve-3d
  points?: Vec3[];
  slabs?: Array<{ y: number; width?: number; depth?: number; colorHex?: string; label?: string }>;
  // audio-spectrum-3d
  radius?: number;
  barCount?: number;
  // torus-ring-3d
  ringHeight?: number;
  segments?: Array<{ frac: number; colorHex: string; extrudeY?: number }>;
  // circuit-loop-3d
  loopRadius?: number;
  // pyramid-3d
  cohorts?: Array<{ left: number; right: number; colorHex?: string }>;
  // diverging-bridge-3d
  posValue?: number;
  negValue?: number;
  // chronicle-corridor-3d
  stelaeCount?: number;
  spacingZ?: number;
}

export interface SpatialShockwaveSpec {
  atSec: number;
  center: Vec3;
  colorHex?: string;
  maxRadius?: number;
  durationSec?: number;
}

export interface SpatialPhotoPlateSpec {
  key: string;
  src?: string;
  mediaRef?: string;
  position: Vec3;
  enterSec: number;
  exitSec: number;
  widthPx?: number;
  heightPx?: number;
  title?: string;
  sourceLabel?: string;
  tiltYDeg?: number;
  tint?: 'editorial' | 'noir' | 'warm-archive';
}

export interface SpatialCalloutSpec {
  key: string;
  position: Vec3;
  leaderTarget3d?: Vec3;
  enterSec: number;
  exitSec: number;
  kicker?: string;
  headline: string;
  subline?: string;
  counterFrom?: number;
  counterTo?: number;
  counterSuffix?: string;
  counterDecimals?: number;
  accentHex?: string;
  align?: 'left' | 'center' | 'right';
  size?: 'hero' | 'large' | 'label';
  surface?: 'glass-dark' | 'bare-light' | 'bare-dark' | 'paper-badge';
}

export interface SpatialWorldContent {
  zones: SpatialZoneSpec[];
  cameraWaypoints: SpatialCameraWaypoint[];
  meshes: SpatialMeshSpec[];
  shockwaves?: SpatialShockwaveSpec[];
  plates?: SpatialPhotoPlateSpec[];
  callouts?: SpatialCalloutSpec[];
}

export interface EvaluatedCamera3D {
  eye: Vec3;
  target: Vec3;
  fovDeg: number;
  rollDeg: number;
  focusDist: number;
  aperture: number;
  projView: Mat4;
}

export interface ProjectedScreenPoint {
  x: number;
  y: number;
  ndcZ: number;
  depth: number;
  visible: boolean;
  scale: number;
}

// ---------------------------------------------------------------------------
// Pure 3D Math Library (exported for unit tests & emitted identically in JS)
// ---------------------------------------------------------------------------

export function mat4Multiply(a: Mat4, b: Mat4): Mat4 {
  const out = new Array<number>(16).fill(0);
  for (let col = 0; col < 4; col++) {
    for (let row = 0; row < 4; row++) {
      out[col * 4 + row] =
        a[0 * 4 + row] * b[col * 4 + 0] +
        a[1 * 4 + row] * b[col * 4 + 1] +
        a[2 * 4 + row] * b[col * 4 + 2] +
        a[3 * 4 + row] * b[col * 4 + 3];
    }
  }
  return out;
}

export function mat4Perspective(fovDeg: number, aspect: number, near = 10, far = 12000): Mat4 {
  const f = 1 / Math.tan(((fovDeg * Math.PI) / 180) * 0.5);
  const nf = 1 / (near - far);
  return [
    f / Math.max(0.01, aspect), 0, 0, 0,
    0, f, 0, 0,
    0, 0, (far + near) * nf, -1,
    0, 0, 2 * far * near * nf, 0,
  ];
}

function normalize3(v: Vec3): Vec3 {
  const len = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / len, v[1] / len, v[2] / len];
}

function cross3(a: Vec3, b: Vec3): Vec3 {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}

function dot3(a: Vec3, b: Vec3): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

export function mat4LookAtWithRoll(eye: Vec3, target: Vec3, rollDeg = 0): Mat4 {
  const zAxis = normalize3([eye[0] - target[0], eye[1] - target[1], eye[2] - target[2]]);
  const r = (rollDeg * Math.PI) / 180;
  const upBase: Vec3 = [Math.sin(r), Math.cos(r), 0];
  let xAxis = cross3(upBase, zAxis);
  if (Math.hypot(xAxis[0], xAxis[1], xAxis[2]) < 1e-4) {
    xAxis = cross3([0, 0, 1], zAxis);
  }
  xAxis = normalize3(xAxis);
  const yAxis = cross3(zAxis, xAxis);
  return [
    xAxis[0], yAxis[0], zAxis[0], 0,
    xAxis[1], yAxis[1], zAxis[1], 0,
    xAxis[2], yAxis[2], zAxis[2], 0,
    -dot3(xAxis, eye), -dot3(yAxis, eye), -dot3(zAxis, eye), 1,
  ];
}

export function projectWorldToScreen(
  point: Vec3,
  projView: Mat4,
  width = 1920,
  height = 1080,
): ProjectedScreenPoint {
  const x = point[0];
  const y = point[1];
  const z = point[2];
  const cx = projView[0] * x + projView[4] * y + projView[8] * z + projView[12];
  const cy = projView[1] * x + projView[5] * y + projView[9] * z + projView[13];
  const cz = projView[2] * x + projView[6] * y + projView[10] * z + projView[14];
  const cw = projView[3] * x + projView[7] * y + projView[11] * z + projView[15];
  if (cw <= 1) {
    return { x: -9999, y: -9999, ndcZ: 2, depth: cw, visible: false, scale: 0 };
  }
  const ndcX = cx / cw;
  const ndcY = cy / cw;
  const ndcZ = cz / cw;
  return {
    x: (ndcX * 0.5 + 0.5) * width,
    y: (-ndcY * 0.5 + 0.5) * height,
    ndcZ,
    depth: cw,
    visible: ndcZ >= -1 && ndcZ <= 1.25,
    scale: Math.max(0.18, Math.min(3.5, 920 / Math.max(120, cw))),
  };
}

export function computeDofBlurPx(depth: number, focusDist: number, aperture = 0.004): number {
  const delta = Math.abs(depth - focusDist);
  const raw = Math.max(0, (delta - 180) * aperture);
  return Number(Math.min(10, raw).toFixed(2));
}

function catmullRom1D(p0: number, p1: number, p2: number, p3: number, u: number): number {
  const u2 = u * u;
  const u3 = u2 * u;
  return (
    0.5 *
    (2 * p1 +
      (-p0 + p2) * u +
      (2 * p0 - 5 * p1 + 4 * p2 - p3) * u2 +
      (-p0 + 3 * p1 - 3 * p2 + p3) * u3)
  );
}

function evalSpatialEasing(p: number, easing: SpatialEasing = 'quintSnap'): number {
  const u = Math.max(0, Math.min(1, p));
  if (easing === 'glide') {
    return u < 0.5 ? 4 * u * u * u : 1 - Math.pow(-2 * u + 2, 3) / 2;
  }
  if (easing === 'anticipateLaunch') {
    if (u < 0.22) {
      const k = u / 0.22;
      return -0.06 * Math.sin(k * Math.PI);
    }
    const k = (u - 0.22) / 0.78;
    return k * k * k;
  }
  if (easing === 'springCrisp') {
    return 1 - Math.exp(-5.4 * u) * Math.cos(6.8 * u);
  }
  if (easing === 'springHeavy') {
    return 1 - Math.exp(-4.2 * u) * Math.cos(5.2 * u);
  }
  // quintSnap (fast launch, silky landing)
  return 1 - Math.pow(1 - u, 4);
}

export function evaluateCameraSpline3D(
  waypoints: SpatialCameraWaypoint[],
  tSec: number,
  width = 1920,
  height = 1080,
): EvaluatedCamera3D {
  const sorted = [...(waypoints || [])].sort((a, b) => a.atSec - b.atSec);
  if (!sorted.length) {
    const eye: Vec3 = [0, 260, 920];
    const target: Vec3 = [0, 220, 0];
    return {
      eye,
      target,
      fovDeg: 48,
      rollDeg: 0,
      focusDist: 920,
      aperture: 0.0025,
      projView: mat4Multiply(mat4Perspective(48, width / height), mat4LookAtWithRoll(eye, target, 0)),
    };
  }
  if (tSec <= sorted[0].atSec || sorted.length === 1) {
    const w = sorted[0];
    const fov = w.fovDeg ?? 48;
    const roll = w.rollDeg ?? 0;
    return {
      eye: [...w.eye] as Vec3,
      target: [...w.target] as Vec3,
      fovDeg: fov,
      rollDeg: roll,
      focusDist: w.focusDist ?? Math.hypot(w.eye[0] - w.target[0], w.eye[1] - w.target[1], w.eye[2] - w.target[2]),
      aperture: w.aperture ?? 0.0025,
      projView: mat4Multiply(mat4Perspective(fov, width / height), mat4LookAtWithRoll(w.eye, w.target, roll)),
    };
  }
  const last = sorted[sorted.length - 1];
  if (tSec >= last.atSec) {
    const fov = last.fovDeg ?? 48;
    const roll = last.rollDeg ?? 0;
    return {
      eye: [...last.eye] as Vec3,
      target: [...last.target] as Vec3,
      fovDeg: fov,
      rollDeg: roll,
      focusDist: last.focusDist ?? Math.hypot(last.eye[0] - last.target[0], last.eye[1] - last.target[1], last.eye[2] - last.target[2]),
      aperture: last.aperture ?? 0.0025,
      projView: mat4Multiply(mat4Perspective(fov, width / height), mat4LookAtWithRoll(last.eye, last.target, roll)),
    };
  }

  let idx = 0;
  for (let i = 0; i < sorted.length - 1; i++) {
    if (tSec >= sorted[i].atSec && tSec <= sorted[i + 1].atSec) {
      idx = i;
      break;
    }
  }
  const p0 = sorted[Math.max(0, idx - 1)];
  const p1 = sorted[idx];
  const p2 = sorted[idx + 1];
  const p3 = sorted[Math.min(sorted.length - 1, idx + 2)];
  const rawU = (tSec - p1.atSec) / Math.max(0.001, p2.atSec - p1.atSec);
  const u = Math.max(-0.08, Math.min(1.08, evalSpatialEasing(rawU, p2.easing || 'glide')));

  const eye: Vec3 = [
    catmullRom1D(p0.eye[0], p1.eye[0], p2.eye[0], p3.eye[0], u),
    catmullRom1D(p0.eye[1], p1.eye[1], p2.eye[1], p3.eye[1], u),
    catmullRom1D(p0.eye[2], p1.eye[2], p2.eye[2], p3.eye[2], u),
  ];
  const target: Vec3 = [
    catmullRom1D(p0.target[0], p1.target[0], p2.target[0], p3.target[0], u),
    catmullRom1D(p0.target[1], p1.target[1], p2.target[1], p3.target[1], u),
    catmullRom1D(p0.target[2], p1.target[2], p2.target[2], p3.target[2], u),
  ];
  const fovDeg = (p1.fovDeg ?? 48) + ((p2.fovDeg ?? 48) - (p1.fovDeg ?? 48)) * Math.max(0, Math.min(1, u));
  const rollDeg = (p1.rollDeg ?? 0) + ((p2.rollDeg ?? 0) - (p1.rollDeg ?? 0)) * Math.max(0, Math.min(1, u));
  const focusDist =
    (p1.focusDist ?? 900) + ((p2.focusDist ?? 900) - (p1.focusDist ?? 900)) * Math.max(0, Math.min(1, u));
  const aperture =
    (p1.aperture ?? 0.0028) + ((p2.aperture ?? 0.0028) - (p1.aperture ?? 0.0028)) * Math.max(0, Math.min(1, u));

  return {
    eye,
    target,
    fovDeg,
    rollDeg,
    focusDist,
    aperture,
    projView: mat4Multiply(mat4Perspective(fovDeg, width / height), mat4LookAtWithRoll(eye, target, rollDeg)),
  };
}

function computeFlatNormals(positions: number[], indices: number[]): number[] {
  const normals = new Array<number>(positions.length).fill(0);
  for (let i = 0; i + 2 < indices.length; i += 3) {
    const a = (indices[i] ?? 0) * 3;
    const b = (indices[i + 1] ?? 0) * 3;
    const c = (indices[i + 2] ?? 0) * 3;
    const ux = (positions[b] ?? 0) - (positions[a] ?? 0);
    const uy = (positions[b + 1] ?? 0) - (positions[a + 1] ?? 0);
    const uz = (positions[b + 2] ?? 0) - (positions[a + 2] ?? 0);
    const vx = (positions[c] ?? 0) - (positions[a] ?? 0);
    const vy = (positions[c + 1] ?? 0) - (positions[a + 1] ?? 0);
    const vz = (positions[c + 2] ?? 0) - (positions[a + 2] ?? 0);
    const nx = uy * vz - uz * vy;
    const ny = uz * vx - ux * vz;
    const nz = ux * vy - uy * vx;
    for (const base of [a, b, c]) {
      normals[base] = (normals[base] ?? 0) + nx;
      normals[base + 1] = (normals[base + 1] ?? 0) + ny;
      normals[base + 2] = (normals[base + 2] ?? 0) + nz;
    }
  }
  for (let i = 0; i + 2 < normals.length; i += 3) {
    const x = normals[i] ?? 0;
    const y = normals[i + 1] ?? 0;
    const z = normals[i + 2] ?? 0;
    const l = Math.hypot(x, y, z) || 1;
    normals[i] = x / l;
    normals[i + 1] = y / l;
    normals[i + 2] = z / l;
  }
  return normals;
}

/**
 * Ensures a `SpatialMeshSpec` with `customMesh` has valid, non-degenerate UVs
 * (and normals) before WebGL serialization. When `autoUv` is enabled (or not
 * explicitly disabled) and UVs are missing/degenerate, runs the local UV-atlas
 * pipeline, splits seam vertices cleanly, and attaches `uvAtlasStats`.
 */
export function ensureSpatialMeshUvs(mesh: SpatialMeshSpec): SpatialMeshSpec {
  const cm = mesh.customMesh;
  if (!cm || !Array.isArray(cm.positions) || cm.positions.length < 9) {
    return mesh;
  }

  const posCount = Math.floor(cm.positions.length / 3);
  const rawIndices =
    Array.isArray(cm.indices) && cm.indices.length >= 3
      ? cm.indices.slice()
      : Array.from({ length: posCount }, (_, i) => i);
  const rawNormals =
    Array.isArray(cm.normals) && cm.normals.length >= posCount * 3
      ? cm.normals.slice()
      : computeFlatNormals(cm.positions, rawIndices);

  const geom: ThreeBufferGeometryLike = {
    attributes: {
      position: {
        array: cm.positions,
        itemSize: 3,
        count: posCount,
      },
      normal: {
        array: rawNormals,
        itemSize: 3,
        count: posCount,
      },
      ...(Array.isArray(cm.uvs) && cm.uvs.length >= posCount * 2
        ? {
            uv: {
              array: cm.uvs,
              itemSize: 2,
              count: Math.floor(cm.uvs.length / 2),
            },
          }
        : {}),
    },
    index: {
      array: rawIndices,
      itemSize: 1,
      count: rawIndices.length,
    },
  };

  if (mesh.autoUv === false) {
    return {
      ...mesh,
      customMesh: {
        ...cm,
        positions: cm.positions.slice(),
        indices: rawIndices,
        normals: rawNormals,
      },
    };
  }

  const result = ensureGeometryUvAtlasLocal(geom, {
    preset: mesh.uvPreset ?? 'balanced',
    channel: 'uv',
  });

  if (!result.generated) {
    return {
      ...mesh,
      customMesh: {
        ...cm,
        positions: cm.positions.slice(),
        indices: rawIndices,
        normals: rawNormals,
        uvs: cm.uvs ? cm.uvs.slice() : undefined,
      },
    };
  }

  const outPos = Array.from(result.geometry.attributes.position!.array);
  const outNorm = Array.from(result.geometry.attributes.normal!.array);
  const outUv = Array.from(result.geometry.attributes.uv!.array);
  const outIdx = result.geometry.index ? Array.from(result.geometry.index.array) : rawIndices;

  return {
    ...mesh,
    customMesh: {
      positions: outPos,
      indices: outIdx,
      normals: outNorm,
      uvs: outUv,
    },
    uvAtlasStats: result.stats ?? undefined,
  };
}

function toMediaUrl(p?: string): string {
  if (!p) return '';
  if (p.startsWith('http://') || p.startsWith('https://') || p.startsWith('file://') || p.startsWith('data:')) {
    return p;
  }
  return pathToFileURL(p).href;
}

// ---------------------------------------------------------------------------
// HTML Renderer (Full-bleed WebGL1 3D canvas + Projected 4x4 Vector/Photo HUD)
// ---------------------------------------------------------------------------

export function renderSpatialWorldHtml(scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext): string {
  const tokens: ResolvedColorTokens =
    ctx.tokens ||
    buildResolvedTokens({
      canvas: ctx.canvasBg,
      cardDark: ctx.darkBg,
      ink: ctx.inkColor,
      muted: ctx.mutedColor,
      accent: ctx.accentHex,
    });
  const world = (scene.content || scene.archetypeData || {}) as Partial<SpatialWorldContent>;
  const plates = Array.isArray(world.plates) ? world.plates : [];
  const callouts = Array.isArray(world.callouts) ? world.callouts : [];

  const platesHtml = plates
    .map((pl, i) => {
      const src = toMediaUrl(pl.src || (pl as any).imageSrc || '');
      const w = pl.widthPx ?? 560;
      const h = pl.heightPx ?? 340;
      const filterCss =
        pl.tint === 'warm-archive'
          ? 'sepia(0.28) contrast(1.08) brightness(0.96)'
          : pl.tint === 'noir'
            ? 'grayscale(0.75) contrast(1.18) brightness(0.92)'
            : 'contrast(1.06) saturate(0.92)';
      return `<div class="sw-plate" data-sw-plate="${i}" data-cue-target="plates[${i}]" style="position:absolute;left:0;top:0;width:${w}px;height:${h}px;opacity:0;transform-origin:center center;will-change:transform,opacity,filter;pointer-events:none;">
        <div style="position:relative;width:100%;height:100%;border-radius:18px;overflow:hidden;border:2px solid rgba(255,255,255,0.22);box-shadow:0 36px 90px rgba(0,0,0,0.48),0 0 0 1px rgba(200,62,43,0.35);background:#0D111A;">
          ${src ? `<img src="${escHtml(src)}" style="width:100%;height:100%;object-fit:cover;filter:${filterCss};display:block;" />` : ''}
          <div style="position:absolute;inset:0;background:linear-gradient(180deg,rgba(10,14,22,0.08) 0%,rgba(10,14,22,0.68) 100%);"></div>
          ${pl.title || pl.sourceLabel ? `<div style="position:absolute;left:22px;right:22px;bottom:18px;display:flex;align-items:flex-end;justify-content:space-between;gap:12px;">
            ${pl.title ? `<span style="font-family:var(--font-display),serif;font-weight:800;font-size:26px;color:#FBF8F2;text-shadow:0 4px 16px rgba(0,0,0,0.65);">${formatFrenchTypography(pl.title)}</span>` : '<span></span>'}
            ${pl.sourceLabel ? `<span style="font-family:var(--font-mono),monospace;font-size:12px;font-weight:700;letter-spacing:0.06em;padding:4px 10px;border-radius:6px;background:rgba(17,21,30,0.78);color:#E5E0D5;border:1px solid rgba(255,255,255,0.18);white-space:nowrap;">${formatFrenchTypography(pl.sourceLabel)}</span>` : ''}
          </div>` : ''}
          <div style="position:absolute;top:12px;left:12px;width:28px;height:28px;border-top:3px solid ${tokens.accent};border-left:3px solid ${tokens.accent};border-radius:4px 0 0 0;"></div>
          <div style="position:absolute;bottom:12px;right:12px;width:28px;height:28px;border-bottom:3px solid ${tokens.accent};border-right:3px solid ${tokens.accent};border-radius:0 0 4px 0;"></div>
        </div>
      </div>`;
    })
    .join('\n');

  const calloutsHtml = callouts
    .map((co, i) => {
      const surface = co.surface || 'bare-dark';
      const accent = co.accentHex || tokens.accent;
      const isDark = surface === 'bare-dark' || surface === 'glass-dark';
      const inkCol = isDark ? '#FBF8F2' : '#141413';
      const subCol = isDark ? 'rgba(251,248,242,0.82)' : 'rgba(20,20,19,0.78)';
      const headSize = co.size === 'hero' ? '108px' : co.size === 'large' ? '64px' : '38px';
      const boxStyle =
        surface === 'glass-dark'
          ? 'background:rgba(14,18,28,0.78);border:1.5px solid rgba(255,255,255,0.18);backdrop-filter:blur(12px);padding:26px 34px;border-radius:20px;box-shadow:0 28px 70px rgba(0,0,0,0.45);'
          : surface === 'paper-badge'
            ? `background:rgba(251,248,242,0.94);border:2px solid ${accent};padding:18px 28px;border-radius:16px;box-shadow:0 20px 50px rgba(17,21,30,0.18);`
            : 'padding:8px 4px;';
      const align = co.align || 'center';
      return `<div class="sw-callout" data-sw-callout="${i}" data-cue-target="callouts[${i}]" style="position:absolute;left:0;top:0;opacity:0;transform-origin:center center;text-align:${align};will-change:transform,opacity,filter;pointer-events:none;${boxStyle}">
        ${co.kicker ? `<div class="sw-kicker" style="font-family:var(--font-mono),monospace;font-size:17px;font-weight:800;letter-spacing:0.18em;text-transform:uppercase;color:${accent};margin-bottom:10px;">${formatFrenchTypography(co.kicker)}</div>` : ''}
        <div class="sw-head-wrap" style="overflow:hidden;padding-bottom:6px;">
          <div class="sw-head" style="font-family:var(--font-display),serif;font-weight:900;font-size:${headSize};line-height:1.02;letter-spacing:-0.025em;color:${inkCol};text-shadow:${isDark ? '0 10px 36px rgba(0,0,0,0.58)' : '0 4px 18px rgba(244,239,230,0.9)'};white-space:nowrap;">${formatFrenchTypography(co.headline)}</div>
        </div>
        <div class="sw-underline" style="height:5px;border-radius:999px;background:${accent};margin:${align === 'center' ? '10px auto 0' : align === 'right' ? '10px 0 0 auto' : '10px 0 0 0'};width:100%;transform-origin:${align === 'right' ? 'right' : align === 'left' ? 'left' : 'center'} center;transform:scaleX(0);"></div>
        ${co.subline ? `<div class="sw-sub" style="font-family:var(--font-body),sans-serif;font-size:26px;font-weight:600;line-height:1.3;color:${subCol};margin-top:12px;max-width:760px;text-shadow:${isDark ? '0 4px 18px rgba(0,0,0,0.65)' : '0 2px 10px rgba(244,239,230,0.95)'};">${formatFrenchTypography(co.subline)}</div>` : ''}
      </div>`;
    })
    .join('\n');

  const preparedMeshes = Array.isArray(world.meshes)
    ? world.meshes.map((m) => {
        const next = ensureSpatialMeshUvs(m);
        return {
          ...next,
          ...(next.textureSrc ? { textureSrc: toMediaUrl(next.textureSrc) } : {}),
          ...(next.videoSrc ? { videoSrc: toMediaUrl(next.videoSrc) } : {}),
        };
      })
    : [];
  const preparedWorld = { ...world, meshes: preparedMeshes };
  const safeWorldJson = JSON.stringify(preparedWorld).replace(/</g, '\\u003c').replace(/'/g, '&#39;');
  return `<div class="sw-root fixed inset-0 w-full h-full overflow-hidden" style="position:fixed;inset:0;width:1920px;height:1080px;background:#0C1018;">
    <canvas id="sw-webgl" width="1920" height="1080" style="position:absolute;inset:0;width:1920px;height:1080px;display:block;"></canvas>
    <svg id="sw-leaders" viewBox="0 0 1920 1080" width="1920" height="1080" style="position:absolute;inset:0;width:1920px;height:1080px;pointer-events:none;overflow:visible;"></svg>
    <div id="mde-spatial-hud" style="position:absolute;inset:0;width:1920px;height:1080px;pointer-events:none;overflow:hidden;">
      ${platesHtml}
      ${calloutsHtml}
    </div>
    <div id="sw-vignette" style="position:absolute;inset:0;pointer-events:none;background:radial-gradient(ellipse at 50% 50%, rgba(0,0,0,0) 56%, rgba(8,10,16,0.48) 100%);"></div>
    <script id="sw-world-data" type="application/json">${safeWorldJson}</script>
  </div>`;
}

// ---------------------------------------------------------------------------
// Deterministic Browser WebGL1 3D Engine + Projected HUD Runtime
// ---------------------------------------------------------------------------

export function buildSpatialWorldRuntimeJs(durationSec: number): string {
  const dur = Math.max(0.5, durationSec).toFixed(4);
  return `
const _SW_DUR = ${dur};
let _swState = null;

function _swHexToRgb(hex) {
  const s = String(hex || '#11151E').trim().replace('#', '');
  const f = s.length === 3 ? s[0]+s[0]+s[1]+s[1]+s[2]+s[2] : s.padEnd(6, '0').slice(0, 6);
  const n = parseInt(f, 16) || 0;
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}
function _swMixHex(a, b, t) {
  if (typeof mdeMixOklabHex === 'function') return mdeMixOklabHex(a, b, t);
  const ra = _swHexToRgb(a), rb = _swHexToRgb(b);
  const u = Math.max(0, Math.min(1, t));
  const r = Math.round((ra[0] + (rb[0] - ra[0]) * u) * 255);
  const g = Math.round((ra[1] + (rb[1] - ra[1]) * u) * 255);
  const bl = Math.round((ra[2] + (rb[2] - ra[2]) * u) * 255);
  return '#' + [r, g, bl].map((v) => v.toString(16).padStart(2, '0')).join('');
}
function _swEase(p, mode) {
  const u = Math.max(0, Math.min(1, p));
  if (mode === 'glide') return u < 0.5 ? 4*u*u*u : 1 - Math.pow(-2*u+2, 3)/2;
  if (mode === 'anticipateLaunch') {
    if (u < 0.22) return -0.06 * Math.sin((u / 0.22) * Math.PI);
    const k = (u - 0.22) / 0.78;
    return k * k * k;
  }
  if (mode === 'springCrisp') return 1 - Math.exp(-5.4 * u) * Math.cos(6.8 * u);
  if (mode === 'springHeavy') return 1 - Math.exp(-4.2 * u) * Math.cos(5.2 * u);
  return 1 - Math.pow(1 - u, 4);
}
function _swCatmull(p0, p1, p2, p3, u) {
  const u2 = u*u, u3 = u2*u;
  return 0.5 * (2*p1 + (-p0+p2)*u + (2*p0-5*p1+4*p2-p3)*u2 + (-p0+3*p1-3*p2+p3)*u3);
}
function _swMat4Mul(a, b) {
  const o = new Float32Array(16);
  for (let c = 0; c < 4; c++) {
    for (let r = 0; r < 4; r++) {
      o[c*4+r] = a[r]*b[c*4] + a[4+r]*b[c*4+1] + a[8+r]*b[c*4+2] + a[12+r]*b[c*4+3];
    }
  }
  return o;
}
function _swPersp(fovDeg, aspect, near, far) {
  const f = 1 / Math.tan((fovDeg * Math.PI / 180) * 0.5);
  const nf = 1 / (near - far);
  return new Float32Array([f/aspect,0,0,0, 0,f,0,0, 0,0,(far+near)*nf,-1, 0,0,2*far*near*nf,0]);
}
function _swNorm(v) {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0]/l, v[1]/l, v[2]/l];
}
function _swCross(a, b) {
  return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
}
function _swDot(a, b) { return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]; }
function _swLookAtRoll(eye, tgt, rollDeg) {
  const z = _swNorm([eye[0]-tgt[0], eye[1]-tgt[1], eye[2]-tgt[2]]);
  const r = rollDeg * Math.PI / 180;
  const up = [Math.sin(r), Math.cos(r), 0];
  let x = _swCross(up, z);
  if (Math.hypot(x[0], x[1], x[2]) < 1e-4) x = _swCross([0,0,1], z);
  x = _swNorm(x);
  const y = _swCross(z, x);
  return new Float32Array([
    x[0], y[0], z[0], 0,
    x[1], y[1], z[1], 0,
    x[2], y[2], z[2], 0,
    -_swDot(x, eye), -_swDot(y, eye), -_swDot(z, eye), 1
  ]);
}
function _swModelTRS(tx, ty, tz, sx, sy, sz, rzDeg, rxDeg) {
  const rz = (rzDeg || 0) * Math.PI / 180;
  const cz = Math.cos(rz), szr = Math.sin(rz);
  const rx = (rxDeg || 0) * Math.PI / 180;
  const cx = Math.cos(rx), sxr = Math.sin(rx);
  // Rz * Rx * S
  return new Float32Array([
    cz*sx, szr*sx, 0, 0,
    -szr*cx*sy, cz*cx*sy, sxr*sy, 0,
    szr*sxr*sz, -cz*sxr*sz, cx*sz, 0,
    tx, ty, tz, 1
  ]);
}
function _swProject(pt, pv) {
  const x = pt[0], y = pt[1], z = pt[2];
  const cx = pv[0]*x + pv[4]*y + pv[8]*z + pv[12];
  const cy = pv[1]*x + pv[5]*y + pv[9]*z + pv[13];
  const cz = pv[2]*x + pv[6]*y + pv[10]*z + pv[14];
  const cw = pv[3]*x + pv[7]*y + pv[11]*z + pv[15];
  if (cw <= 15) return { x: -9999, y: -9999, depth: cw, visible: false, scale: 0 };
  const nx = cx / cw, ny = cy / cw, nz = cz / cw;
  return {
    x: (nx * 0.5 + 0.5) * 1920,
    y: (-ny * 0.5 + 0.5) * 1080,
    depth: cw,
    visible: nz >= -1 && nz <= 1.25,
    scale: Math.max(0.24, Math.min(2.6, 980 / Math.max(180, cw)))
  };
}
function _swEvalCamRaw(wps, t) {
  if (!wps.length) return { eye:[0,260,920], target:[0,220,0], fov:48, roll:0, focusDist:920, aperture:0.002 };
  if (t <= wps[0].atSec) {
    const w = wps[0];
    return { eye:w.eye.slice(), target:w.target.slice(), fov:w.fovDeg||48, roll:w.rollDeg||0, focusDist:w.focusDist||920, aperture:w.aperture??0.0025 };
  }
  const L = wps[wps.length-1];
  if (t >= L.atSec) {
    return { eye:L.eye.slice(), target:L.target.slice(), fov:L.fovDeg||48, roll:L.rollDeg||0, focusDist:L.focusDist||920, aperture:L.aperture??0.0025 };
  }
  let idx = 0;
  for (let i = 0; i < wps.length - 1; i++) {
    if (t >= wps[i].atSec && t <= wps[i+1].atSec) { idx = i; break; }
  }
  const p0 = wps[Math.max(0, idx-1)], p1 = wps[idx], p2 = wps[idx+1], p3 = wps[Math.min(wps.length-1, idx+2)];
  const rawU = (t - p1.atSec) / Math.max(0.001, p2.atSec - p1.atSec);
  const u = Math.max(-0.08, Math.min(1.08, _swEase(rawU, p2.easing || 'glide')));
  const uc = Math.max(0, Math.min(1, u));
  return {
    eye: [0,1,2].map((k) => _swCatmull(p0.eye[k], p1.eye[k], p2.eye[k], p3.eye[k], u)),
    target: [0,1,2].map((k) => _swCatmull(p0.target[k], p1.target[k], p2.target[k], p3.target[k], u)),
    fov: (p1.fovDeg||48) + ((p2.fovDeg||48)-(p1.fovDeg||48)) * uc,
    roll: (p1.rollDeg||0) + ((p2.rollDeg||0)-(p1.rollDeg||0)) * uc,
    focusDist: (p1.focusDist||900) + ((p2.focusDist||900)-(p1.focusDist||900)) * uc,
    aperture: (p1.aperture??0.0025) + ((p2.aperture??0.0025)-(p1.aperture??0.0025)) * uc
  };
}
function _swBuildBoxData() {
  // 36 vertices: x,y,z,nx,ny,nz,u,v (stride 32 bytes)
  const uvs = [[0,0],[1,0],[1,1], [0,0],[1,1],[0,1]];
  const faces = [
    { n:[0,0,1],  v:[[-.5,-.5,.5],[.5,-.5,.5],[.5,.5,.5], [-.5,-.5,.5],[.5,.5,.5],[-.5,.5,.5]] },
    { n:[0,0,-1], v:[[.5,-.5,-.5],[-.5,-.5,-.5],[-.5,.5,-.5], [.5,-.5,-.5],[-.5,.5,-.5],[.5,.5,-.5]] },
    { n:[1,0,0],  v:[[.5,-.5,.5],[.5,-.5,-.5],[.5,.5,-.5], [.5,-.5,.5],[.5,.5,-.5],[.5,.5,.5]] },
    { n:[-1,0,0], v:[[ -.5,-.5,-.5],[-.5,-.5,.5],[-.5,.5,.5], [-.5,-.5,-.5],[-.5,.5,.5],[-.5,.5,-.5]] },
    { n:[0,1,0],  v:[[-.5,.5,.5],[.5,.5,.5],[.5,.5,-.5], [-.5,.5,.5],[.5,.5,-.5],[-.5,.5,-.5]] },
    { n:[0,-1,0], v:[[-.5,-.5,-.5],[.5,-.5,-.5],[.5,-.5,.5], [-.5,-.5,-.5],[.5,-.5,.5],[-.5,-.5,.5]] }
  ];
  const arr = [];
  for (const f of faces) {
    for (let i = 0; i < 6; i++) {
      const p = f.v[i], uv = uvs[i];
      arr.push(p[0],p[1],p[2],f.n[0],f.n[1],f.n[2],uv[0],uv[1]);
    }
  }
  return new Float32Array(arr);
}
function _swBindTexEntry(gl, url, isVideo) {
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([255,255,255,255]));
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  const entry = { tex, ready: false, isVideo: !!isVideo, el: null };
  if (isVideo) {
    const vid = document.createElement('video');
    vid.crossOrigin = 'anonymous';
    vid.muted = true;
    vid.loop = true;
    vid.playsInline = true;
    vid.src = url;
    vid.addEventListener('loadeddata', () => { entry.ready = true; });
    entry.el = vid;
  } else {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => {
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
      entry.ready = true;
    };
    img.src = url;
    entry.el = img;
  }
  return entry;
}
function _swGetTex(st, m) {
  const url = m.videoSrc || m.textureSrc;
  if (!url) return null;
  if (!st.texCache) st.texCache = new Map();
  let entry = st.texCache.get(url);
  if (!entry) {
    entry = _swBindTexEntry(st.gl, url, !!m.videoSrc);
    st.texCache.set(url, entry);
  }
  if (entry.isVideo && entry.ready && entry.el && entry.el.readyState >= 2) {
    st.gl.bindTexture(st.gl.TEXTURE_2D, entry.tex);
    st.gl.texImage2D(st.gl.TEXTURE_2D, 0, st.gl.RGBA, st.gl.RGBA, st.gl.UNSIGNED_BYTE, entry.el);
  }
  return entry.ready ? entry.tex : null;
}
function _swGetCustomMeshBuf(st, m) {
  const cm = m.customMesh;
  if (!cm || !Array.isArray(cm.positions) || cm.positions.length < 9) return null;
  if (!st.customMeshCache) st.customMeshCache = new Map();
  const key = m.key || '';
  const cached = st.customMeshCache.get(key);
  if (cached) return cached;
  const gl = st.gl;
  const vCount = Math.floor(cm.positions.length / 3);
  const norms = Array.isArray(cm.normals) && cm.normals.length >= vCount * 3 ? cm.normals : [];
  const uvs = Array.isArray(cm.uvs) && cm.uvs.length >= vCount * 2 ? cm.uvs : [];
  const interleaved = new Float32Array(vCount * 8);
  for (let i = 0; i < vCount; i++) {
    interleaved[i * 8 + 0] = cm.positions[i * 3 + 0] || 0;
    interleaved[i * 8 + 1] = cm.positions[i * 3 + 1] || 0;
    interleaved[i * 8 + 2] = cm.positions[i * 3 + 2] || 0;
    interleaved[i * 8 + 3] = norms[i * 3 + 0] || 0;
    interleaved[i * 8 + 4] = norms[i * 3 + 1] || 1;
    interleaved[i * 8 + 5] = norms[i * 3 + 2] || 0;
    interleaved[i * 8 + 6] = uvs[i * 2 + 0] || 0;
    interleaved[i * 8 + 7] = uvs[i * 2 + 1] || 0;
  }
  const vbo = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
  gl.bufferData(gl.ARRAY_BUFFER, interleaved, gl.STATIC_DRAW);
  const indices = Array.isArray(cm.indices) && cm.indices.length >= 3 ? cm.indices : Array.from({ length: vCount }, (_, i) => i);
  const ibo = gl.createBuffer();
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ibo);
  const useU32 = vCount > 65535 && !!gl.getExtension('OES_element_index_uint');
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, useU32 ? new Uint32Array(indices) : new Uint16Array(indices), gl.STATIC_DRAW);
  const entry = { vbo, ibo, count: indices.length, type: useU32 ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT };
  st.customMeshCache.set(key, entry);
  return entry;
}
function _swInit() {
  if (_swState) return _swState;
  const dataEl = document.getElementById('sw-world-data');
  const canvas = document.getElementById('sw-webgl');
  if (!dataEl || !canvas) return null;
  let world = {};
  try { world = JSON.parse(dataEl.textContent || '{}'); } catch { return null; }
  const gl = canvas.getContext('webgl', { antialias: true, alpha: false, preserveDrawingBuffer: true });
  if (!gl) return null;

  const mkShader = (ty, src) => {
    const s = gl.createShader(ty);
    gl.shaderSource(s, src);
    gl.compileShader(s);
    return s;
  };
  const mkProg = (vs, fs) => {
    const p = gl.createProgram();
    gl.attachShader(p, mkShader(gl.VERTEX_SHADER, vs));
    gl.attachShader(p, mkShader(gl.FRAGMENT_SHADER, fs));
    gl.linkProgram(p);
    return p;
  };

  // 1. Sky dome gradient program (full-screen triangle, depth write off)
  const skyProg = mkProg(
    'attribute vec2 a_pos; varying vec2 v_uv; void main(){ v_uv = a_pos*0.5+0.5; gl_Position = vec4(a_pos,0.999,1.0); }',
    'precision mediump float; varying vec2 v_uv; uniform vec3 u_zenith, u_horizon; uniform float u_pulse, u_glowScale; void main(){ float h = clamp(pow(v_uv.y, 0.72), 0.0, 1.0); vec3 col = mix(u_horizon, u_zenith, h); float glow = exp(-pow(v_uv.y - 0.36, 2.0) * 14.0) * (0.14 + u_pulse * 0.22) * u_glowScale; col += vec3(0.78, 0.26, 0.16) * glow; gl_FragColor = vec4(col, 1.0); }'
  );
  const skyBuf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, skyBuf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1, 3,-1, -1,3]), gl.STATIC_DRAW);

  // Compute adaptive bounding corridor from cameraWaypoints & meshes so long 60s flights stay richly populated
  let minX = -600, maxX = 2800, minZ = -4800, maxZ = 900;
  const _wps = Array.isArray(world.cameraWaypoints) ? world.cameraWaypoints : [];
  const _ms = Array.isArray(world.meshes) ? world.meshes : [];
  if (_wps.length || _ms.length) {
    minX = Infinity; maxX = -Infinity; minZ = Infinity; maxZ = -Infinity;
    for (const wp of _wps) {
      if (wp && Array.isArray(wp.eye)) { minX = Math.min(minX, wp.eye[0]); maxX = Math.max(maxX, wp.eye[0]); minZ = Math.min(minZ, wp.eye[2]); maxZ = Math.max(maxZ, wp.eye[2]); }
      if (wp && Array.isArray(wp.target)) { minX = Math.min(minX, wp.target[0]); maxX = Math.max(maxX, wp.target[0]); minZ = Math.min(minZ, wp.target[2]); maxZ = Math.max(maxZ, wp.target[2]); }
    }
    for (const mm of _ms) {
      if (mm && Array.isArray(mm.position)) { minX = Math.min(minX, mm.position[0]); maxX = Math.max(maxX, mm.position[0]); minZ = Math.min(minZ, mm.position[2]); maxZ = Math.max(maxZ, mm.position[2]); }
    }
    if (!Number.isFinite(minX)) { minX = -600; maxX = 2800; minZ = -4800; maxZ = 900; }
  }
  const boundMinX = minX - 1400, boundMaxX = maxX + 1400;
  const boundMinZ = minZ - 2200, boundMaxZ = maxZ + 1000;

  // 2. Architectural floor grid + radial shockwaves (world plane Y=0)
  const floorProg = mkProg(
    'attribute vec3 a_pos; uniform mat4 u_pv; varying vec3 v_w; void main(){ v_w = a_pos; gl_Position = u_pv * vec4(a_pos,1.0); }',
    'precision mediump float; varying vec3 v_w; uniform vec3 u_fogCol, u_eye, u_gridCol, u_swCenter, u_swCol; uniform float u_swRad, u_swAlpha, u_fogDens; void main(){ vec2 g = abs(fract(v_w.xz / 180.0 - 0.5) - 0.5); float line = 1.0 - smoothstep(0.012, 0.028, min(g.x, g.y)); vec2 gm = abs(fract(v_w.xz / 900.0 - 0.5) - 0.5); float major = 1.0 - smoothstep(0.006, 0.018, min(gm.x, gm.y)); float d = length(v_w - u_eye); float fog = 1.0 - exp(-d * u_fogDens); vec3 col = mix(u_fogCol * 0.86, u_gridCol, clamp(line*0.32 + major*0.58, 0.0, 1.0)); float rDist = length(v_w.xz - u_swCenter.xz); float ring = exp(-pow(rDist - u_swRad, 2.0) / 2600.0) * u_swAlpha; col = mix(col, u_swCol, clamp(ring, 0.0, 1.0)); col = mix(col, u_fogCol, clamp(fog, 0.0, 1.0)); gl_FragColor = vec4(col, clamp((1.0 - fog*0.85) * (0.28 + major*0.42 + line*0.20 + ring*0.9), 0.0, 1.0)); }'
  );
  const floorBuf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, floorBuf);
  const fX0 = boundMinX - 4000, fX1 = boundMaxX + 4000, fZ0 = boundMaxZ + 3000, fZ1 = boundMinZ - 4000;
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([fX0,0,fZ0, fX1,0,fZ0, fX1,0,fZ1, fX0,0,fZ0, fX1,0,fZ1, fX0,0,fZ1]), gl.STATIC_DRAW);

  // 3. Lit 3D mesh shader (directional + hemisphere + Fresnel rim + emissive + optional UV texture + exponential fog)
  const meshProg = mkProg(
    'attribute vec3 a_pos, a_norm; attribute vec2 a_uv; uniform mat4 u_pv, u_model; varying vec3 v_n, v_w; varying vec2 v_uv; void main(){ vec4 wp = u_model * vec4(a_pos, 1.0); v_w = wp.xyz; v_n = normalize(mat3(u_model) * a_norm); v_uv = a_uv; gl_Position = u_pv * wp; }',
    'precision mediump float; varying vec3 v_n, v_w; varying vec2 v_uv; uniform vec3 u_col, u_emissive, u_fogCol, u_eye; uniform float u_fogDens, u_alpha, u_glow, u_useTex; uniform sampler2D u_tex; void main(){ vec3 N = normalize(v_n); vec3 V = normalize(u_eye - v_w); vec3 L1 = normalize(vec3(0.45, 0.82, 0.38)); vec3 L2 = normalize(vec3(-0.6, 0.35, -0.7)); float diff1 = max(dot(N, L1), 0.0); float diff2 = max(dot(N, L2), 0.0) * 0.42; float hemi = 0.24 + 0.22 * N.y; float rim = pow(1.0 - max(dot(N, V), 0.0), 2.8); vec3 H = normalize(L1 + V); float spec = pow(max(dot(N, H), 0.0), 28.0) * 0.38; vec3 baseCol = mix(u_col, texture2D(u_tex, v_uv).rgb, clamp(u_useTex, 0.0, 1.0)); vec3 col = baseCol * (hemi + diff1 * 0.78 + diff2) + vec3(1.0, 0.96, 0.90) * spec + u_emissive * (u_glow + rim * 0.95); float d = length(v_w - u_eye); float fog = 1.0 - exp(-d * u_fogDens); col = mix(col, u_fogCol, clamp(fog, 0.0, 0.95)); float outA = u_alpha >= 0.98 ? 1.0 : u_alpha * (1.0 - fog * 0.45); gl_FragColor = vec4(col, outA); }'
  );
  const boxBuf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, boxBuf);
  gl.bufferData(gl.ARRAY_BUFFER, _swBuildBoxData(), gl.STATIC_DRAW);

  // 4. Volumetric 3D bokeh particles (420 points spanning adaptive corridor)
  const partProg = mkProg(
    'attribute vec3 a_pos; attribute float a_seed; uniform mat4 u_pv; uniform float u_time, u_rms; varying float v_a; void main(){ vec3 p = a_pos; p.y += sin(u_time * 0.7 + a_seed * 6.283) * 28.0; p.x += cos(u_time * 0.45 + a_seed * 9.4) * 22.0; gl_Position = u_pv * vec4(p, 1.0); float dist = max(80.0, gl_Position.w); gl_PointSize = clamp((2400.0 / dist) * (1.0 + u_rms * 0.75) * (0.7 + fract(a_seed * 3.1) * 0.9), 4.0, 34.0); v_a = clamp(1.0 - dist / 4600.0, 0.12, 0.85); }',
    'precision mediump float; varying float v_a; uniform vec3 u_pCol; void main(){ vec2 c = gl_PointCoord - 0.5; float r = length(c); if (r > 0.5) discard; float alpha = smoothstep(0.5, 0.06, r) * v_a; gl_FragColor = vec4(u_pCol, alpha); }'
  );
  const pCount = 420;
  const pData = new Float32Array(pCount * 4);
  const noise = (s, x) => { const v = Math.sin(s * 12.9898 + x * 78.233) * 43758.5453; return v - Math.floor(v); };
  const spanX = Math.max(1200, boundMaxX - boundMinX);
  const spanZ = Math.max(2400, boundMaxZ - boundMinZ);
  for (let i = 0; i < pCount; i++) {
    pData[i*4+0] = boundMinX + noise(i+1, 1.1) * spanX;
    pData[i*4+1] = 20 + noise(i+1, 2.7) * 2400;
    pData[i*4+2] = boundMaxZ - noise(i+1, 4.3) * spanZ;
    pData[i*4+3] = noise(i+1, 6.9);
  }
  const partBuf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, partBuf);
  gl.bufferData(gl.ARRAY_BUFFER, pData, gl.STATIC_DRAW);

  // Ambient architectural context pillars flanking the adaptive 3D flight corridor (32 pillars)
  const ctxPillars = [];
  for (let i = 0; i < 32; i++) {
    const side = i % 2 === 0 ? -1 : 1;
    const zFrac = i / 31;
    const z = boundMaxZ - 400 - zFrac * (spanZ - 800);
    // Find nearest waypoint X at this Z to flank the actual camera path
    let baseX = (minX + maxX) * 0.5;
    if (_wps.length) {
      let bestDist = Infinity;
      for (const wp of _wps) {
        const dz = Math.abs((wp.target ? wp.target[2] : 0) - z);
        if (dz < bestDist) { bestDist = dz; baseX = wp.target ? wp.target[0] : baseX; }
      }
    }
    const x = baseX + side * (860 + noise(i+7, 2.3) * 620);
    const h = 220 + noise(i+13, 4.1) * 760;
    const w = 90 + noise(i+3, 5.7) * 140;
    ctxPillars.push({ x, z, w, h });
  }

  _swState = { gl, world, skyProg, skyBuf, floorProg, floorBuf, meshProg, boxBuf, partProg, partBuf, pCount, ctxPillars };
  return _swState;
}

function _swDrawBox(st, pv, fogCol, fogDens, eye, model, col, emissive, alpha, glow) {
  const gl = st.gl;
  gl.uniformMatrix4fv(gl.getUniformLocation(st.meshProg, 'u_model'), false, model);
  gl.uniform3fv(gl.getUniformLocation(st.meshProg, 'u_col'), col);
  gl.uniform3fv(gl.getUniformLocation(st.meshProg, 'u_emissive'), emissive);
  gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_alpha'), alpha);
  gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_glow'), glow);
  gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_useTex'), 0.0);
  gl.drawArrays(gl.TRIANGLES, 0, 36);
}

function updateSpatialWorld(t) {
  const st = _swInit();
  if (!st) return;
  const gl = st.gl;
  const w = st.world;
  const zones = Array.isArray(w.zones) ? w.zones : [];
  const wps = Array.isArray(w.cameraWaypoints) ? w.cameraWaypoints : [];
  const meshes = Array.isArray(w.meshes) ? w.meshes : [];
  const shockwaves = Array.isArray(w.shockwaves) ? w.shockwaves : [];
  const plates = Array.isArray(w.plates) ? w.plates : [];
  const callouts = Array.isArray(w.callouts) ? w.callouts : [];

  // Audio RMS envelope lookup (frame-exact)
  const rmsArr = (typeof window !== 'undefined' && Array.isArray(window.mdeAudioRms)) ? window.mdeAudioRms : [];
  const fpsVal = (typeof window !== 'undefined' && Number(window.mdeFps)) ? Number(window.mdeFps) : 24;
  const rIdx = Math.max(0, Math.min(rmsArr.length - 1, Math.floor(t * fpsVal)));
  const rms = rmsArr.length ? Number(rmsArr[rIdx] || 0) : (0.28 + 0.18 * Math.sin(t * 7.5));

  // Zone palette blending (OKLab)
  let fogHex = '#11151E', zenHex = '#0C101A', horHex = '#1D2434', accHex = '#C83E2B';
  for (let i = 0; i < zones.length; i++) {
    const z = zones[i];
    if (t >= z.startSec && t <= z.endSec) {
      fogHex = z.fogHex || fogHex;
      zenHex = z.zenithHex || zenHex;
      horHex = z.horizonHex || horHex;
      accHex = z.accentHex || accHex;
      if (i > 0 && t - z.startSec < 1.15) {
        const zp = zones[i - 1];
        const b = _swEase((t - z.startSec) / 1.15, 'glide');
        fogHex = _swMixHex(zp.fogHex, z.fogHex, b);
        zenHex = _swMixHex(zp.zenithHex, z.zenithHex, b);
        horHex = _swMixHex(zp.horizonHex, z.horizonHex, b);
      }
      break;
    }
  }
  const fogCol = _swHexToRgb(fogHex);
  const zenCol = _swHexToRgb(zenHex);
  const horCol = _swHexToRgb(horHex);
  const accCol = _swHexToRgb(accHex);
  const isBrightFog = (fogCol[0] * 0.299 + fogCol[1] * 0.587 + fogCol[2] * 0.114) > 0.55;
  const fogDens = isBrightFog ? 0.00030 : 0.00036;

  // Evaluate 6-DOF spline camera + automatic lateral banking + breathing + RMS micro-shake
  const cam = _swEvalCamRaw(wps, t);
  const camNext = _swEvalCamRaw(wps, Math.min(_SW_DUR, t + 0.08));
  const vx = (camNext.eye[0] - cam.eye[0]) / 0.08;
  const autoBank = Math.max(-7, Math.min(7, -vx * 0.0038));
  const breatheX = Math.sin(t * 0.9) * 8 + Math.sin(t * 1.9) * 3;
  const breatheY = Math.cos(t * 0.72) * 6;
  const shake = rms > 0.55 ? (rms - 0.55) * 14 : 0;
  const eye = [cam.eye[0] + breatheX, cam.eye[1] + breatheY + Math.sin(t * 23) * shake, cam.eye[2]];
  const roll = cam.roll + autoBank + Math.sin(t * 0.65) * 0.5;
  const proj = _swPersp(cam.fov, 1920 / 1080, 12, 12000);
  const view = _swLookAtRoll(eye, cam.target, roll);
  const pv = _swMat4Mul(proj, view);

  gl.viewport(0, 0, 1920, 1080);
  gl.clearColor(fogCol[0], fogCol[1], fogCol[2], 1.0);
  gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

  // PASS 1: Sky dome
  gl.disable(gl.DEPTH_TEST);
  gl.useProgram(st.skyProg);
  gl.bindBuffer(gl.ARRAY_BUFFER, st.skyBuf);
  const sPos = gl.getAttribLocation(st.skyProg, 'a_pos');
  gl.enableVertexAttribArray(sPos);
  gl.vertexAttribPointer(sPos, 2, gl.FLOAT, false, 0, 0);
  gl.uniform3fv(gl.getUniformLocation(st.skyProg, 'u_zenith'), zenCol);
  gl.uniform3fv(gl.getUniformLocation(st.skyProg, 'u_horizon'), horCol);
  gl.uniform1f(gl.getUniformLocation(st.skyProg, 'u_pulse'), rms);
  gl.uniform1f(gl.getUniformLocation(st.skyProg, 'u_glowScale'), isBrightFog ? 0.22 : 1.0);
  gl.drawArrays(gl.TRIANGLES, 0, 3);

  // PASS 1.5: Planar floor mirror reflections (under Y=0) + architectural context pillars
  gl.enable(gl.DEPTH_TEST);
  gl.useProgram(st.meshProg);
  gl.bindBuffer(gl.ARRAY_BUFFER, st.boxBuf);
  const mrPos = gl.getAttribLocation(st.meshProg, 'a_pos');
  const mrNorm = gl.getAttribLocation(st.meshProg, 'a_norm');
  const mrUv = gl.getAttribLocation(st.meshProg, 'a_uv');
  gl.enableVertexAttribArray(mrPos);
  gl.vertexAttribPointer(mrPos, 3, gl.FLOAT, false, 32, 0);
  gl.enableVertexAttribArray(mrNorm);
  gl.vertexAttribPointer(mrNorm, 3, gl.FLOAT, false, 32, 12);
  if (mrUv >= 0) { gl.enableVertexAttribArray(mrUv); gl.vertexAttribPointer(mrUv, 2, gl.FLOAT, false, 32, 24); }
  gl.uniform1i(gl.getUniformLocation(st.meshProg, 'u_tex'), 0);
  gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_useTex'), 0.0);
  gl.uniformMatrix4fv(gl.getUniformLocation(st.meshProg, 'u_pv'), false, pv);
  gl.uniform3fv(gl.getUniformLocation(st.meshProg, 'u_fogCol'), fogCol);
  gl.uniform3fv(gl.getUniformLocation(st.meshProg, 'u_eye'), eye);
  gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_fogDens'), fogDens);

  // Subtle mirror reflection of active hero monoliths & portals beneath the glass floor
  for (const m of meshes) {
    if (t < m.enterSec - 0.1 || (m.exitSec && t > m.exitSec + 0.5)) continue;
    const localT = Math.max(0, t - m.enterSec);
    const col = _swHexToRgb(m.colorHex || accHex);
    const emi = _swHexToRgb(m.emissiveHex || m.colorHex || accHex);
    const pos = m.position || [0,0,0];
    if (m.type === 'portal-arch') {
      const s = _swEase(Math.min(1, localT / 0.85), 'quintSnap');
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0]-210, -260*s, pos[2], 54, 520*s, 96, 0, 0), col, emi, 0.16, 0.25);
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0]+210, -260*s, pos[2], 54, 520*s, 96, 0, 0), col, emi, 0.16, 0.25);
    } else if (m.type === 'monolith-tower' && !m.dropFromY) {
      const p = _swEase(Math.min(1, localT / 1.15), m.easing || 'springHeavy');
      const curH = Math.max(8, (m.height || 520) * p);
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], -(pos[1] + curH*0.5), pos[2], m.width || 180, curH, m.depth || 180, 0, 0), col, emi, 0.15, 0.18);
    } else if (m.type === 'audio-spectrum-3d') {
      const count = m.barCount || 48, rad = m.radius || 520;
      for (let i = 0; i < count; i += 2) {
        const ang = -Math.PI * 0.85 + (i / (count - 1)) * Math.PI * 0.7;
        const h = Math.max(20, 40 + rms * 280 * Math.sin((i / (count - 1)) * Math.PI));
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0] + Math.cos(ang)*rad, -h*0.5, pos[2] + Math.sin(ang)*rad, 18, h, 24, 0, 0), [0.78,0.24,0.17], [0.78,0.24,0.17], 0.14, 0.25);
      }
    } else if (m.type === 'torus-ring-3d') {
      const rad = m.radius || 320;
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], -120, pos[2], rad*1.2, 24, rad*1.2, 0, 0), col, emi, 0.10, 0.18);
    } else if (m.type === 'diverging-bridge-3d') {
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], -110, pos[2], 70, 220, 90, 0, 0), col, emi, 0.13, 0.18);
    } else if (m.type === 'pyramid-3d') {
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], -200, pos[2], 140, 400, 110, 0, 0), col, emi, 0.12, 0.16);
    }
  }

  // PASS 2: Infinite architectural floor + active radial shockwave
  gl.enable(gl.DEPTH_TEST);
  gl.useProgram(st.floorProg);
  gl.bindBuffer(gl.ARRAY_BUFFER, st.floorBuf);
  const fPos = gl.getAttribLocation(st.floorProg, 'a_pos');
  gl.enableVertexAttribArray(fPos);
  gl.vertexAttribPointer(fPos, 3, gl.FLOAT, false, 0, 0);
  gl.uniformMatrix4fv(gl.getUniformLocation(st.floorProg, 'u_pv'), false, pv);
  gl.uniform3fv(gl.getUniformLocation(st.floorProg, 'u_fogCol'), fogCol);
  gl.uniform3fv(gl.getUniformLocation(st.floorProg, 'u_eye'), eye);
  gl.uniform3fv(gl.getUniformLocation(st.floorProg, 'u_gridCol'), isBrightFog ? [0.22,0.24,0.28] : [0.35,0.44,0.58]);
  gl.uniform1f(gl.getUniformLocation(st.floorProg, 'u_fogDens'), fogDens);
  let swC = [0,0,0], swR = 0, swA = 0, swCol = accCol;
  for (const sw of shockwaves) {
    const dt = t - sw.atSec;
    const swDur = sw.durationSec || 2.0;
    if (dt >= 0 && dt <= swDur) {
      const p = dt / swDur;
      swC = sw.center || [0,0,0];
      swR = (sw.maxRadius || 1200) * _swEase(p, 'quintSnap');
      swA = (1 - p) * 0.95;
      swCol = _swHexToRgb(sw.colorHex || accHex);
    }
  }
  gl.uniform3fv(gl.getUniformLocation(st.floorProg, 'u_swCenter'), swC);
  gl.uniform3fv(gl.getUniformLocation(st.floorProg, 'u_swCol'), swCol);
  gl.uniform1f(gl.getUniformLocation(st.floorProg, 'u_swRad'), swR);
  gl.uniform1f(gl.getUniformLocation(st.floorProg, 'u_swAlpha'), swA);
  gl.drawArrays(gl.TRIANGLES, 0, 6);

  // PASS 3: Lit 3D Meshes
  gl.useProgram(st.meshProg);
  gl.bindBuffer(gl.ARRAY_BUFFER, st.boxBuf);
  const mPos = gl.getAttribLocation(st.meshProg, 'a_pos');
  const mNorm = gl.getAttribLocation(st.meshProg, 'a_norm');
  const mUv = gl.getAttribLocation(st.meshProg, 'a_uv');
  gl.enableVertexAttribArray(mPos);
  gl.vertexAttribPointer(mPos, 3, gl.FLOAT, false, 32, 0);
  gl.enableVertexAttribArray(mNorm);
  gl.vertexAttribPointer(mNorm, 3, gl.FLOAT, false, 32, 12);
  if (mUv >= 0) { gl.enableVertexAttribArray(mUv); gl.vertexAttribPointer(mUv, 2, gl.FLOAT, false, 32, 24); }
  gl.uniform1i(gl.getUniformLocation(st.meshProg, 'u_tex'), 0);
  gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_useTex'), 0.0);
  gl.uniformMatrix4fv(gl.getUniformLocation(st.meshProg, 'u_pv'), false, pv);
  gl.uniform3fv(gl.getUniformLocation(st.meshProg, 'u_fogCol'), fogCol);
  gl.uniform3fv(gl.getUniformLocation(st.meshProg, 'u_eye'), eye);
  gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_fogDens'), fogDens);

  // Ambient architectural context pillars flanking the 3D flight corridor (adaptive day/night palette)
  const ctxCol = isBrightFog ? [0.76, 0.71, 0.63] : [0.09, 0.12, 0.18];
  const ctxEmi = isBrightFog ? [0.55, 0.48, 0.38] : [0.16, 0.22, 0.34];
  const ctxAlpha = isBrightFog ? 0.48 : 0.72;
  for (const cp of st.ctxPillars || []) {
    _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(cp.x, cp.h * 0.5, cp.z, cp.w, cp.h, cp.w, 0, 0), ctxCol, ctxEmi, ctxAlpha, 0.08);
  }

  for (const m of meshes) {
    if (t < m.enterSec - 0.1 || (m.exitSec && t > m.exitSec + 0.5)) continue;
    const localT = Math.max(0, t - m.enterSec);
    const col = _swHexToRgb(m.colorHex || accHex);
    const emi = _swHexToRgb(m.emissiveHex || m.colorHex || accHex);
    const pos = m.position || [0,0,0];

    if (m.type === 'portal-arch') {
      // Monumental 3D Yen gate frame the camera dives right through
      const s = _swEase(Math.min(1, localT / 0.85), 'quintSnap');
      const glow = 0.25 + rms * 0.45;
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0]-210, pos[1]+260*s, pos[2], 54, 520*s, 96, 0, 0), col, emi, 1, glow);
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0]+210, pos[1]+260*s, pos[2], 54, 520*s, 96, 0, 0), col, emi, 1, glow);
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], pos[1]+520*s, pos[2], 560, 56, 110, 0, 0), col, emi, 1, glow+0.12);
      // Cross-bars styled like a monumental architectural ¥ portal
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0]-160, pos[1]+430*s, pos[2]+20, 42, 240*s, 52, -24, 0), col, emi, 1, glow);
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0]+160, pos[1]+430*s, pos[2]+20, 42, 240*s, 52, 24, 0), col, emi, 1, glow);
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], pos[1]+30, pos[2], 520, 22, 120, 0, 0), [0.15,0.18,0.24], emi, 0.9, 0.15);
    } else if (m.type === 'monolith-tower') {
      const p = _swEase(Math.min(1, localT / 1.15), m.easing || 'springHeavy');
      const w = m.width || 180, d = m.depth || 180, targetH = m.height || 520;
      let curH = Math.max(8, targetH * p);
      let cy = pos[1] + curH * 0.5;
      if (m.dropFromY) {
        curH = targetH;
        const dropY = m.dropFromY + (pos[1] - m.dropFromY) * p;
        cy = dropY + targetH * 0.5;
      }
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], cy, pos[2], w, curH, d, 0, 0), col, emi, 1, 0.14 + rms * 0.2);
      // Glowing crown rim
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], cy + curH*0.5 + 8, pos[2], w*1.06, 16, d*1.06, 0, 0), emi, emi, 1, 0.58 + rms * 0.35);
    } else if (m.type === 'balance-beam-3d') {
      const len = m.beamLength || 680;
      const tiltTarget = m.tiltDeg !== undefined ? m.tiltDeg : -21;
      const p = _swEase(Math.min(1, localT / 1.45), 'springHeavy');
      const ang = tiltTarget * p + Math.sin(t * 1.8) * 0.8;
      const rad = ang * Math.PI / 180;
      // Fulcrum base
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], pos[1]+140, pos[2], 74, 280, 96, 0, 0), [0.14,0.16,0.22], emi, 1, 0.15);
      // Pivot cap
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], pos[1]+290, pos[2], 54, 54, 118, 45, 0), emi, emi, 1, 0.5);
      // Rotating beam
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], pos[1]+290, pos[2], len, 32, 74, ang, 0), [0.18,0.21,0.28], emi, 1, 0.12);
      // Left (France) & Right (Japan) suspended weights
      const hx = (len * 0.44) * Math.cos(rad);
      const hy = (len * 0.44) * Math.sin(rad);
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0]-hx, pos[1]+290-hy+56, pos[2], 140, 112, 140, 0, 0), [0.18,0.29,0.44], [0.22,0.42,0.72], 1, 0.22);
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0]+hx, pos[1]+290+hy+92, pos[2], 210, 184, 210, 0, 0), col, emi, 1, 0.34 + rms * 0.28);
    } else if (m.type === 'ribbon-curve-3d') {
      const pts = Array.isArray(m.points) ? m.points : [];
      const slabs = Array.isArray(m.slabs) ? m.slabs : [];
      for (const sl of slabs) {
        const sc = _swHexToRgb(sl.colorHex || '#3B5E8C');
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], sl.y, pos[2], sl.width || 920, 12, sl.depth || 420, 0, 0), sc, sc, 0.32, 0.25);
      }
      const prog = _swEase(Math.min(1, localT / 3.2), 'quintSnap');
      const maxSeg = Math.max(1, pts.length - 1);
      const activeFloat = prog * maxSeg;
      for (let s = 0; s < maxSeg; s++) {
        if (s > activeFloat) break;
        const frac = Math.min(1, activeFloat - s);
        const a = pts[s], b = pts[s+1];
        const bx = a[0] + (b[0]-a[0])*frac, by = a[1] + (b[1]-a[1])*frac, bz = a[2] + (b[2]-a[2])*frac;
        const dx = bx-a[0], dy = by-a[1], dz = bz-a[2];
        const segLen = Math.hypot(dx, dy, dz) || 1;
        const angZ = Math.atan2(dy, dx) * 180 / Math.PI;
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS((a[0]+bx)/2, (a[1]+by)/2, (a[2]+bz)/2, segLen+10, 32, 46, angZ, 0), col, emi, 1, 0.42 + rms * 0.25);
        // Architectural vertical support column under each reached vertex
        if (a[1] > 20) {
          _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(a[0], a[1] * 0.5, a[2], 18, a[1], 18, 0, 0), [0.22,0.28,0.40], emi, 0.55, 0.14);
        }
        if (s === maxSeg - 1 && frac > 0.92) {
          // Glowing summit beacon pillar at 207 %
          _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(b[0], b[1] * 0.5, b[2], 28, b[1], 28, 0, 0), col, emi, 0.78, 0.55 + rms * 0.35);
        }
      }
    } else if (m.type === 'audio-spectrum-3d') {
      const count = m.barCount || 48;
      const rad = m.radius || 520;
      for (let i = 0; i < count; i++) {
        const ang = -Math.PI * 0.85 + (i / (count - 1)) * Math.PI * 0.7;
        const bx = pos[0] + Math.cos(ang) * rad;
        const bz = pos[2] + Math.sin(ang) * rad;
        const bell = Math.sin((i / (count - 1)) * Math.PI);
        const env = rmsArr.length ? Number(rmsArr[Math.max(0, Math.min(rmsArr.length - 1, rIdx - Math.abs(i - count/2) * 0.35))] || rms) : rms;
        const wave = 0.45 + 0.55 * Math.sin(t * 9.0 + i * 0.65);
        const h = Math.max(20, (40 + env * 380 * bell * wave + Math.sin(t * 2.2 + i * 0.3) * 16));
        const bCol = i % 3 === 0 ? [0.78,0.24,0.17] : (i % 2 === 0 ? [0.72,0.54,0.26] : [0.22,0.32,0.48]);
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(bx, pos[1] + h * 0.5, bz, 18, h, 24, 0, 0), bCol, bCol, 0.94, 0.24 + env * 0.55);
      }
    } else if (m.type === 'torus-ring-3d') {
      // 36 beveled prism wedges forming an elevated rotating 3D segmented ring + luminous core plinth
      const segs = Array.isArray(m.segments) && m.segments.length
        ? m.segments
        : [
            { frac: 0.45, colorHex: m.colorHex || '#C83E2B', extrudeY: 118 },
            { frac: 0.42, colorHex: '#2C4A6E', extrudeY: 90 },
            { frac: 0.13, colorHex: '#B88A44', extrudeY: 64 },
          ];
      const rad = m.radius || 320;
      const baseH = m.ringHeight || 86;
      const enterP = _swEase(Math.min(1, localT / 1.15), m.easing || 'springCrisp');
      const rotBase = (t * 10) * Math.PI / 180;
      const wedgeCount = 36;
      const totalFrac = segs.reduce((s, sg) => s + Math.max(0.01, Number(sg.frac || 0)), 0) || 1;
      // Central plinth
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], pos[1] + 22 * enterP, pos[2], 140, 44 * enterP, 140, 0, 0), [0.14,0.17,0.24], emi, 0.92, 0.28 + rms * 0.2);
      for (let i = 0; i < wedgeCount; i++) {
        const fPos = i / wedgeCount;
        let acc = 0, seg = segs[segs.length - 1];
        for (const sg of segs) {
          const share = Math.max(0.01, Number(sg.frac || 0)) / totalFrac;
          if (fPos < acc + share) { seg = sg; break; }
          acc += share;
        }
        const ang = rotBase + (i / wedgeCount) * Math.PI * 2;
        const wx = pos[0] + Math.cos(ang) * rad;
        const wz = pos[2] + Math.sin(ang) * rad;
        const wH = Math.max(12, ((seg.extrudeY || baseH) + Math.sin(t * 2.2 + i * 0.4) * 6 + rms * 14) * enterP);
        const wCol = _swHexToRgb(seg.colorHex || m.colorHex || accHex);
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(wx, pos[1] + 190 + wH * 0.5, wz, 46, wH, 68, 0, 0), wCol, wCol, 0.98, 0.22 + rms * 0.28);
      }
    } else if (m.type === 'circuit-loop-3d') {
      // 4 corner 3D station plinths + 4 glowing elevated bridges + 8 traveling energy cubes
      const r = m.loopRadius || 360;
      const enterP = _swEase(Math.min(1, localT / 0.95), m.easing || 'quintSnap');
      const corners = [
        [pos[0] - r, pos[1] + 120, pos[2] + r * 0.72],
        [pos[0] + r, pos[1] + 120, pos[2] + r * 0.72],
        [pos[0] + r, pos[1] + 120, pos[2] - r * 0.72],
        [pos[0] - r, pos[1] + 120, pos[2] - r * 0.72],
      ];
      for (let i = 0; i < 4; i++) {
        const c = corners[i];
        const next = corners[(i + 1) % 4];
        // Corner station plinth
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(c[0], pos[1] + 62 * enterP, c[2], 124, 124 * enterP, 124, 0, 0), [0.16,0.20,0.28], emi, 1.0, 0.24 + rms * 0.2);
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(c[0], pos[1] + 132 * enterP, c[2], 136, 18, 136, 0, 0), col, emi, 1, 0.55 + rms * 0.3);
        // Elevated connecting bridge
        const mx = (c[0] + next[0]) * 0.5, mz = (c[2] + next[2]) * 0.5;
        const isX = Math.abs(next[0] - c[0]) > Math.abs(next[2] - c[2]);
        const bW = isX ? Math.abs(next[0] - c[0]) : 36;
        const bD = isX ? 36 : Math.abs(next[2] - c[2]);
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(mx, pos[1] + 120 * enterP, mz, bW, 20, bD, 0, 0), col, emi, 0.85, 0.38);
      }
      // 8 traveling glowing energy cubes racing continuously around the loop
      for (let k = 0; k < 8; k++) {
        const uLoop = ((t * 0.42 + k / 8) % 1 + 1) % 1;
        const segIdx = Math.floor(uLoop * 4) % 4;
        const frac = (uLoop * 4) - Math.floor(uLoop * 4);
        const a = corners[segIdx], b = corners[(segIdx + 1) % 4];
        const px = a[0] + (b[0] - a[0]) * frac;
        const pz = a[2] + (b[2] - a[2]) * frac;
        const pulseH = 38 + Math.sin(t * 7 + k) * 8 + rms * 18;
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(px, pos[1] + 150 * enterP, pz, 38, pulseH, 38, (t * 90 + k * 45) % 360, 0), [0.98, 0.72, 0.32], emi, 1, 0.75 + rms * 0.35);
      }
    } else if (m.type === 'pyramid-3d') {
      // 6 bilateral cantilevered 3D demographic cohorts around a luminous central spine
      const cohorts = Array.isArray(m.cohorts) && m.cohorts.length
        ? m.cohorts
        : [
            { left: 0.42, right: 0.44, colorHex: '#3B5E8C' },
            { left: 0.56, right: 0.58, colorHex: '#4B7AB0' },
            { left: 0.72, right: 0.70, colorHex: '#6B93C0' },
            { left: 0.84, right: 0.82, colorHex: '#B88A44' },
            { left: 0.94, right: 0.96, colorHex: '#C83E2B' },
            { left: 0.78, right: 0.88, colorHex: '#E05A47' },
          ];
      const maxSpan = 340;
      const tierH = 66;
      const totalH = cohorts.length * (tierH + 16);
      // Central glowing spine
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], pos[1] + totalH * 0.5, pos[2], 24, totalH, 68, 0, 0), [0.18,0.22,0.30], emi, 0.95, 0.38);
      for (let idx = 0; idx < cohorts.length; idx++) {
        const ch = cohorts[idx];
        const staggerT = Math.max(0, localT - idx * 0.12);
        const ep = _swEase(Math.min(1, staggerT / 0.9), 'springHeavy');
        const lw = Math.max(24, Number(ch.left || 0.5) * maxSpan * ep);
        const rw = Math.max(24, Number(ch.right || 0.5) * maxSpan * ep);
        const ty = pos[1] + 46 + idx * (tierH + 16);
        const tCol = _swHexToRgb(ch.colorHex || m.colorHex || accHex);
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0] - 18 - lw * 0.5, ty, pos[2], lw, tierH, 86, 0, 0), tCol, tCol, 1.0, 0.22 + (idx / cohorts.length) * 0.22);
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0] + 18 + rw * 0.5, ty, pos[2], rw, tierH, 86, 0, 0), tCol, tCol, 1.0, 0.22 + (idx / cohorts.length) * 0.22);
      }
    } else if (m.type === 'diverging-bridge-3d') {
      // Central 0% pier with soaring positive cantilever vs sunken negative crimson trench
      const posV = Math.max(10, Number(m.posValue ?? 82));
      const negV = Math.max(10, Math.abs(Number(m.negValue ?? 28)));
      const ep = _swEase(Math.min(1, localT / 1.25), 'springHeavy');
      const zeroY = pos[1] + 220;
      const posH = Math.min(340, posV * 3.1) * ep;
      const negH = Math.min(200, negV * 4.4) * ep;
      // Central 0% axis pier
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], pos[1] + 220, pos[2], 64, 440, 128, 0, 0), [0.22,0.26,0.34], [0.92,0.90,0.84], 1, 0.26);
      // Zero datum deck bar
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0], zeroY, pos[2], 980, 16, 110, 0, 0), [0.85,0.82,0.75], [0.85,0.82,0.75], 0.65, 0.18);
      // Positive soaring emerald/gold deck (Japan +82 %)
      const pCol = _swHexToRgb(m.colorHex || '#3D8B6E');
      const pEmi = _swHexToRgb(m.emissiveHex || '#B88A44');
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0] - 250, zeroY + posH * 0.5, pos[2], 380, posH, 130, 0, 0), pCol, pEmi, 0.98, 0.34 + rms * 0.22);
      // Twin support stays under positive bridge
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0] - 390, zeroY * 0.5, pos[2], 24, zeroY, 24, 0, 0), [0.25,0.34,0.32], pEmi, 0.72, 0.18);
      // Negative sunken crimson trench (France -28 %)
      _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(pos[0] + 250, zeroY - negH * 0.5, pos[2], 380, negH, 130, 0, 0), [0.78,0.24,0.17], [0.92,0.30,0.22], 0.98, 0.36 + rms * 0.25);
    } else if (m.type === 'chronicle-corridor-3d') {
      // Avenue of staggered illuminated architectural stelae rising sequentially along Z
      const count = Math.max(3, Math.min(14, Number(m.stelaeCount || 7)));
      const stepZ = Number(m.spacingZ || 320);
      for (let i = 0; i < count; i++) {
        const side = i % 2 === 0 ? -1 : 1;
        const sx = pos[0] + side * 340;
        const sz = pos[2] - i * stepZ;
        const staggerT = Math.max(0, localT - i * 0.18);
        const ep = _swEase(Math.min(1, staggerT / 0.85), 'quintSnap');
        const stH = (260 + (i % 3) * 85) * ep;
        const activePulse = Math.max(0, 1 - Math.abs(cam.target[2] - sz) / 600);
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(sx, pos[1] + stH * 0.5, sz, 66, Math.max(10, stH), 140, 0, 0), col, emi, 1.0, 0.14 + activePulse * 0.52 + rms * 0.18);
        // Luminous top blade
        _swDrawBox(st, pv, fogCol, fogDens, eye, _swModelTRS(sx, pos[1] + stH + 12, sz, 78, 18, 152, 0, 0), emi, emi, 1, 0.45 + activePulse * 0.45);
      }
    } else if (m.type === 'custom-mesh-3d') {
      const buf = _swGetCustomMeshBuf(st, m);
      if (buf) {
        const s = _swEase(Math.min(1, localT / 0.85), m.easing || 'quintSnap');
        const tex = _swGetTex(st, m);
        gl.bindBuffer(gl.ARRAY_BUFFER, buf.vbo);
        gl.vertexAttribPointer(mPos, 3, gl.FLOAT, false, 32, 0);
        gl.vertexAttribPointer(mNorm, 3, gl.FLOAT, false, 32, 12);
        if (mUv >= 0) gl.vertexAttribPointer(mUv, 2, gl.FLOAT, false, 32, 24);
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buf.ibo);
        gl.uniformMatrix4fv(gl.getUniformLocation(st.meshProg, 'u_model'), false, _swModelTRS(pos[0], pos[1], pos[2], s, s, s, 0, 0));
        gl.uniform3fv(gl.getUniformLocation(st.meshProg, 'u_col'), col);
        gl.uniform3fv(gl.getUniformLocation(st.meshProg, 'u_emissive'), emi);
        gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_alpha'), 1.0);
        gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_glow'), tex ? 0.08 : (0.18 + rms * 0.2));
        if (tex) {
          gl.activeTexture(gl.TEXTURE0);
          gl.bindTexture(gl.TEXTURE_2D, tex);
          gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_useTex'), 1.0);
        } else {
          gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_useTex'), 0.0);
        }
        gl.drawElements(gl.TRIANGLES, buf.count, buf.type, 0);
        gl.uniform1f(gl.getUniformLocation(st.meshProg, 'u_useTex'), 0.0);
        gl.bindBuffer(gl.ARRAY_BUFFER, st.boxBuf);
        gl.vertexAttribPointer(mPos, 3, gl.FLOAT, false, 32, 0);
        gl.vertexAttribPointer(mNorm, 3, gl.FLOAT, false, 32, 12);
        if (mUv >= 0) gl.vertexAttribPointer(mUv, 2, gl.FLOAT, false, 32, 24);
      }
    }
  }

  // PASS 4: Additive volumetric 3D bokeh particles
  gl.depthMask(false);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE);
  gl.useProgram(st.partProg);
  gl.bindBuffer(gl.ARRAY_BUFFER, st.partBuf);
  const paPos = gl.getAttribLocation(st.partProg, 'a_pos');
  const paSeed = gl.getAttribLocation(st.partProg, 'a_seed');
  gl.enableVertexAttribArray(paPos);
  gl.vertexAttribPointer(paPos, 3, gl.FLOAT, false, 16, 0);
  gl.enableVertexAttribArray(paSeed);
  gl.vertexAttribPointer(paSeed, 1, gl.FLOAT, false, 16, 12);
  gl.uniformMatrix4fv(gl.getUniformLocation(st.partProg, 'u_pv'), false, pv);
  gl.uniform1f(gl.getUniformLocation(st.partProg, 'u_time'), t);
  gl.uniform1f(gl.getUniformLocation(st.partProg, 'u_rms'), rms);
  gl.uniform3fv(gl.getUniformLocation(st.partProg, 'u_pCol'), isBrightFog ? [0.82,0.32,0.22] : [0.98,0.80,0.52]);
  gl.drawArrays(gl.POINTS, 0, st.pCount);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
  gl.depthMask(true);

  // PASS 5: Projected 4x4 Vector/Photo HUD + Rack Focus DOF + Dynamic SVG leader lines
  const leadersSvg = document.getElementById('sw-leaders');
  const leaderParts = [];
  plates.forEach((pl, i) => {
    const el = document.querySelector('[data-sw-plate="' + i + '"]');
    if (!el) return;
    const active = t >= pl.enterSec && t <= pl.exitSec;
    if (!active) { el.style.opacity = '0'; return; }
    const pIn = _swEase(Math.min(1, (t - pl.enterSec) / 0.55), 'quintSnap');
    const pOut = t > pl.exitSec - 0.45 ? Math.max(0, (pl.exitSec - t) / 0.45) : 1;
    const proj = _swProject(pl.position, pv);
    if (!proj.visible) { el.style.opacity = '0'; return; }
    const dof = Math.min(8, Math.max(0, (Math.abs(proj.depth - cam.focusDist) - 220) * cam.aperture));
    const ty = (1 - pIn) * 38;
    const sc = proj.scale * (0.92 + pIn * 0.08);
    const pw = pl.widthPx || 560;
    const ph = pl.heightPx || 340;
    const rawPL = proj.x - pw / 2;
    const rawPT = proj.y - ph / 2 + ty;
    const minPL = Math.max(44, (pw * (sc - 1)) * 0.5 + 36);
    const maxPL = Math.min(1920 - 44 - pw, 1920 - 36 - pw * (1 + (sc - 1) * 0.5));
    const clampPL = maxPL >= minPL ? Math.max(minPL, Math.min(maxPL, rawPL)) : rawPL;
    const clampPT = Math.max(44, Math.min(1080 - 44 - ph, rawPT));
    el.style.opacity = (Math.min(1, pIn * 1.3) * pOut).toFixed(3);
    el.style.filter = dof > 0.4 ? 'blur(' + dof.toFixed(1) + 'px)' : 'none';
    el.style.transform = 'translate3d(' + clampPL.toFixed(1) + 'px,' + clampPT.toFixed(1) + 'px,0) scale(' + sc.toFixed(4) + ') perspective(900px) rotateY(' + (pl.tiltYDeg || 0) + 'deg)';
  });

  callouts.forEach((co, i) => {
    const el = document.querySelector('[data-sw-callout="' + i + '"]');
    if (!el) return;
    const active = t >= co.enterSec && t <= co.exitSec;
    if (!active) { el.style.opacity = '0'; return; }
    const dt = t - co.enterSec;
    const pIn = _swEase(Math.min(1, dt / 0.52), 'springCrisp');
    const pOut = t > co.exitSec - 0.40 ? Math.max(0, (co.exitSec - t) / 0.40) : 1;
    const proj = _swProject(co.position, pv);
    if (!proj.visible) { el.style.opacity = '0'; return; }
    const dof = Math.min(6, Math.max(0, (Math.abs(proj.depth - cam.focusDist) - 320) * (cam.aperture * 0.7)));
    const head = el.querySelector('.sw-head');
    if (head && typeof co.counterTo === 'number') {
      const fromV = typeof co.counterFrom === 'number' ? co.counterFrom : 0;
      const cp = _swEase(Math.min(1, dt / 0.58), 'quintSnap');
      const val = fromV + (co.counterTo - fromV) * cp;
      const dec = co.counterDecimals ?? 0;
      const formatted = val.toFixed(dec).replace('.', ',').replace(/\\B(?=(\\d{3})+(?!\\d))/g, '\\u202F');
      head.textContent = formatted + (co.counterSuffix || '');
    }
    const ul = el.querySelector('.sw-underline');
    if (ul) ul.style.transform = 'scaleX(' + Math.max(0, Math.min(1, _swEase(Math.min(1, (dt - 0.15) / 0.5), 'quintSnap'))).toFixed(3) + ')';
    const sub = el.querySelector('.sw-sub');
    if (sub) {
      const sp = _swEase(Math.min(1, Math.max(0, (dt - 0.18) / 0.45)), 'quintSnap');
      sub.style.opacity = sp.toFixed(3);
      sub.style.transform = 'translate3d(0,' + ((1 - sp) * 16).toFixed(1) + 'px,0)';
    }
    const wEl = el.offsetWidth || 400;
    const hEl = el.offsetHeight || 120;
    const pulse = 1 + (rms > 0.52 ? (rms - 0.52) * 0.08 : 0);
    const sc = proj.scale * pulse * (0.90 + pIn * 0.10);
    const rawLeft = proj.x - wEl / 2;
    const rawTop = proj.y - hEl / 2 + (1 - pIn) * 28;
    const clampedLeft = Math.max(64, Math.min(1920 - 64 - wEl, rawLeft));
    const clampedTop = Math.max(54, Math.min(1080 - 54 - hEl, rawTop));
    el.style.opacity = (Math.min(1, pIn * 1.35) * pOut).toFixed(3);
    el.style.filter = dof > 0.45 ? 'blur(' + dof.toFixed(1) + 'px)' : 'none';
    el.style.transform = 'translate3d(' + clampedLeft.toFixed(1) + 'px,' + clampedTop.toFixed(1) + 'px,0) scale(' + sc.toFixed(4) + ')';
    if (co.leaderTarget3d) {
      const lp = _swProject(co.leaderTarget3d, pv);
      if (lp.visible) {
        const lCol = co.accentHex || accHex;
        leaderParts.push('<line x1="' + (clampedLeft + wEl * 0.5).toFixed(1) + '" y1="' + (clampedTop + hEl * 0.88).toFixed(1) + '" x2="' + lp.x.toFixed(1) + '" y2="' + lp.y.toFixed(1) + '" stroke="' + lCol + '" stroke-width="2.5" stroke-dasharray="6 6" opacity="' + (pIn * pOut * 0.85).toFixed(2) + '" /><circle cx="' + lp.x.toFixed(1) + '" cy="' + lp.y.toFixed(1) + '" r="6" fill="' + lCol + '" opacity="' + (pIn * pOut).toFixed(2) + '" />');
      }
    }
  });
  if (leadersSvg) leadersSvg.innerHTML = leaderParts.join('');
}`;
}

registerLayout({
  id: 'spatial-world',
  family: 'spatial-3d',
  intentTags: ['3d', 'webgl', 'camera', 'spline', 'continuous', 'cinema', 'dof', 'audio-reactive', 'spatial-world'],
  description: 'True continuous WebGL1 3D volumetric cinema stage with 6-DOF Catmull-Rom camera spline, lit 3D monuments, shockwaves, bokeh, Rack Focus DOF photo plates, and audio-reactive 3D spectrum.',
  requiredFields: ['content.zones', 'content.cameraWaypoints'],
  durationSec: { min: 4, ideal: 30, max: 90 },
  tokensUsed: ['canvas', 'surfaceDark', 'inkOnDark', 'accent', 'secondary', 'warning'],
  whenToUse: 'Use as the primary storytelling stage for high-craft documentaries and hero sequences requiring continuous 3D camera choreography and zero static slides.',
  avoidWhen: 'Avoid for verbatim multi-line code diffs.',
  sampleScene: {
    id: 'demo-spatial-world',
    layout: 'spatial-world',
    title: 'Continuous 3D Spatial World',
    content: {
      zones: [{ key: 'z1', kind: 'portal-chamber', startSec: 0, endSec: 6, fogHex: '#11151E', zenithHex: '#0B0F18', horizonHex: '#1B2232' }],
      cameraWaypoints: [{ atSec: 0, eye: [0, 260, 920], target: [0, 240, 0], fovDeg: 48 }],
      meshes: [{ key: 'm1', type: 'portal-arch', position: [0, 0, 0], enterSec: 0 }],
    },
  },
  renderHtml: renderSpatialWorldHtml,
  runtimeJs: (_scene, ctx) => buildSpatialWorldRuntimeJs(ctx.durationSec),
});
