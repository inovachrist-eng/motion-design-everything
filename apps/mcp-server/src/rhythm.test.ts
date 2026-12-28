import { expect, it } from 'vitest';
import { rhythmOf } from './rhythm.ts';

const RATE = 11_025;
/** A drum at each beat, a lighter one between, over a held note: what a simple piece looks like. */
function drums(bpm: number, seconds: number, start = 0): Float32Array {
  const out = new Float32Array(RATE * seconds);
  for (let i = 0; i < out.length; i++) out[i] = 0.05 * Math.sin((2 * Math.PI * 220 * i) / RATE);
  const step = 30 / bpm;
  for (let k = 0, s = start; s < seconds; s += step, k++) {
    const [force, pitch, from] = [k % 2 ? 0.15 : 0.8, k % 2 ? 3000 : 60, Math.round(s * RATE)];
    for (let i = 0; i < 1600 && from + i < out.length; i++) out[from + i]! += force * Math.exp(-i / 300) * Math.sin((2 * Math.PI * pitch * i) / RATE);
  }
  return out;
}

it('finds the tempo and places the beats', () => {
  for (const [bpm, start] of [[128, 0], [92, 0.2], [110, 0.35]] as const) {
    const r = rhythmOf(drums(bpm, 12, start));
    expect(Math.abs(r.bpm! - bpm), `${bpm}: ${r.bpm}`).toBeLessThan(0.6);
    for (const b of r.beats.slice(2, 12)) {
      const away = ((b - start) / (60 / bpm)) % 1;
      expect(Math.min(away, 1 - away) * (60 / bpm), `${bpm}, beat at ${b}`).toBeLessThan(0.04);
    }
  }
});

it('does not invent a beat', () => {
  const held = Float32Array.from({ length: RATE * 8 }, (_, i) => 0.3 * Math.sin((2 * Math.PI * 220 * i) / RATE));
  expect(rhythmOf(held).bpm).toBeNull();
  expect(rhythmOf(new Float32Array(RATE)).beats).toEqual([]);
});
