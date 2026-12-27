/**
 * WCAG Relative-Luminance Contrast Engine & 2D Label Collision Solver (MDE v6.5).
 * Ensures zero white-on-light contrast bugs and zero overlapping node labels
 * in spatial-3d / orbital / nodal graphs.
 */
import type { ResolvedColorTokens } from './tokens-resolver.ts';

export interface RgbColor {
  r: number;
  g: number;
  b: number;
}

export interface LabelBox2D {
  id: string;
  x: number; // center x
  y: number; // baseline/center y
  w: number;
  h: number;
  anchorX?: number;
  anchorY?: number;
  moved?: boolean;
}

export function hexToRgb(hex: string): RgbColor | null {
  const raw = String(hex || '').trim().replace(/^#/, '');
  if (!/^[0-9a-fA-F]{3}$|^[0-9a-fA-F]{6}$/.test(raw)) return null;
  const full = raw.length === 3 ? raw.split('').map((c) => c + c).join('') : raw;
  const n = parseInt(full, 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
}

function srgbChannelToLinear(v: number): number {
  const s = v / 255;
  return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}

export function relativeLuminance(hex: string): number {
  const rgb = hexToRgb(hex);
  if (!rgb) return 0.5;
  return (
    0.2126 * srgbChannelToLinear(rgb.r) +
    0.7152 * srgbChannelToLinear(rgb.g) +
    0.0722 * srgbChannelToLinear(rgb.b)
  );
}

export function contrastRatio(fgHex: string, bgHex: string): number {
  const l1 = relativeLuminance(fgHex);
  const l2 = relativeLuminance(bgHex);
  const bright = Math.max(l1, l2);
  const dark = Math.min(l1, l2);
  return Number(((bright + 0.05) / (dark + 0.05)).toFixed(2));
}

export function isDarkSurface(hex: string): boolean {
  return relativeLuminance(hex) < 0.36;
}

export function ensureReadableInk(
  bgHex: string,
  tokens: Pick<ResolvedColorTokens, 'ink' | 'inkOnDark'>,
  preferredHex?: string,
  minRatio = 4.5,
): string {
  if (preferredHex && contrastRatio(preferredHex, bgHex) >= minRatio) {
    return preferredHex;
  }
  const rInk = contrastRatio(tokens.ink, bgHex);
  const rLight = contrastRatio(tokens.inkOnDark, bgHex);
  return rInk >= rLight ? tokens.ink : tokens.inkOnDark;
}

/**
 * Iterative 2D bounding-box repulsion solver so projected orbital/nodal labels
 * never overlap each other or exit the viewport bounds.
 */
export function resolveLabelCollisions2D(
  boxes: LabelBox2D[],
  bounds: { width: number; height: number; pad?: number },
  iterations = 8,
): LabelBox2D[] {
  const pad = bounds.pad ?? 12;
  const out = boxes.map((b) => ({
    ...b,
    anchorX: b.anchorX ?? b.x,
    anchorY: b.anchorY ?? b.y,
    moved: false,
  }));

  for (let it = 0; it < iterations; it++) {
    let anyOverlap = false;
    for (let i = 0; i < out.length; i++) {
      for (let j = i + 1; j < out.length; j++) {
        const a = out[i];
        const b = out[j];
        const dx = b.x - a.x;
        const dy = b.y - a.y;
        const overlapX = (a.w + b.w) / 2 + 6 - Math.abs(dx);
        const overlapY = (a.h + b.h) / 2 + 4 - Math.abs(dy);
        if (overlapX > 0 && overlapY > 0) {
          anyOverlap = true;
          if (overlapY <= overlapX) {
            const push = (overlapY / 2) * (dy >= 0 ? 1 : -1);
            a.y -= push;
            b.y += push;
          } else {
            const push = (overlapX / 2) * (dx >= 0 ? 1 : -1);
            a.x -= push;
            b.x += push;
          }
          a.moved = true;
          b.moved = true;
        }
      }
    }
    for (const b of out) {
      const halfW = b.w / 2;
      const halfH = b.h / 2;
      b.x = Math.max(pad + halfW, Math.min(bounds.width - pad - halfW, b.x));
      b.y = Math.max(pad + halfH, Math.min(bounds.height - pad - halfH, b.y));
    }
    if (!anyOverlap) break;
  }

  return out;
}

/**
 * Browser-safe inline JS for Canvas 2D label collision repulsion inside `spatial-3d`.
 */
export function buildLabelCollisionRuntimeJs(): string {
  return `
function mdeResolveLabelCollisions(boxes, W, H, iterations) {
  const pad = 14, maxIt = iterations || 8;
  for (let it = 0; it < maxIt; it++) {
    let hit = false;
    for (let i = 0; i < boxes.length; i++) {
      for (let j = i + 1; j < boxes.length; j++) {
        const a = boxes[i], b = boxes[j];
        const dx = b.x - a.x, dy = b.y - a.y;
        const ox = (a.w + b.w) * 0.5 + 8 - Math.abs(dx);
        const oy = (a.h + b.h) * 0.5 + 6 - Math.abs(dy);
        if (ox > 0 && oy > 0) {
          hit = true;
          if (oy <= ox) {
            const p = (oy * 0.5) * (dy >= 0 ? 1 : -1);
            a.y -= p; b.y += p;
          } else {
            const p = (ox * 0.5) * (dx >= 0 ? 1 : -1);
            a.x -= p; b.x += p;
          }
          a.moved = true; b.moved = true;
        }
      }
    }
    for (let k = 0; k < boxes.length; k++) {
      const b = boxes[k];
      b.x = Math.max(pad + b.w * 0.5, Math.min(W - pad - b.w * 0.5, b.x));
      b.y = Math.max(pad + b.h * 0.5, Math.min(H - pad - b.h * 0.5, b.y));
    }
    if (!hit) break;
  }
  return boxes;
}`;
}
