import { expect, it } from 'vitest';
import { GREY, tintOf } from './pictures';

const fill = (...colors: number[][]) => new Uint8ClampedArray(Array.from({ length: 100 }, (_, i) => [...colors[i % colors.length], 255]).flat());

it('keeps the strong colour of a picture and stays grey for a grey one', () => {
  expect(tintOf(fill([20, 20, 22], [230, 120, 30])).hue).toBeCloseTo(27, 0);
  // Red sits on both ends of the wheel: its average must not fall on the other side.
  const { hue } = tintOf(fill([220, 30, 50], [220, 50, 30]));
  expect(Math.min(hue, 360 - hue)).toBeLessThan(12);
  expect(tintOf(fill([128, 128, 130]))).toBe(GREY);
});
