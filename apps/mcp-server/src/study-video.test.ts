import { describe, expect, it } from 'vitest';
// @ts-expect-error -- plain JavaScript, run by itself too
import { contrast, cutsOf, paletteOf, rolesOf } from '../../../scripts/study-video.mjs';

const [W, H] = [64, 36];
type Dot = (x: number, y: number) => [number, number, number];
const frame = (dot: Dot) => Uint8Array.from(Array.from({ length: W * H }, (_, i) => dot(i % W, Math.floor(i / W))).flat());
const scene = (k: number, shift = 0) => frame((x, y) => { const v = Math.sin((x + shift) * (0.2 + k * 0.13) + k * 2) * Math.cos(y * (0.3 + k * 0.07)); return [120 + 100 * v * Math.sin(k), 120 + 100 * v * Math.cos(k * 1.7), 60 + (k * 53) % 150]; });

describe('the study of a video', () => {
  it('finds twelve cuts, and takes neither a pan nor a flash for one', () => {
    const at: number[] = [];
    const frames: Uint8Array[] = [];
    for (let k = 0; k < 13; k++) { if (k) at.push(frames.length); for (let i = 0; i < 14 + (k * 7) % 30; i++) frames.push(scene(k, i * 0.4)); }
    frames[at[4]! + 9] = frame(() => [255, 255, 255]);
    const { cuts } = cutsOf(frames, 30);
    expect(cuts).toEqual(at);
  });
  it('sees a slow fade as no cut', () => {
    const frames = Array.from({ length: 60 }, (_, i) => { const [a, b] = [scene(1), scene(5)]; return a.map((v, j) => v + ((b[j]! - v) * i) / 59); });
    expect(cutsOf(frames, 30).cuts).toEqual([]);
  });
  it('gives colours that can be read on their background, light or dark', () => {
    for (const [ground, word] of [[[16, 18, 24], [240, 240, 236]], [[244, 240, 230], [24, 22, 20]]] as [[number, number, number], [number, number, number]][]) {
      const roles = rolesOf(paletteOf([frame((x, y) => (y > 30 ? word : x > 56 ? [255, 90, 30] : ground))]));
      expect(contrast(roles.text, roles.background)).toBeGreaterThan(7);
      expect(roles.accent).toBe('#ff5a1e');
    }
  });
});
