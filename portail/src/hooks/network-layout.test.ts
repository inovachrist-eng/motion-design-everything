import { expect, it } from 'vitest';
import { Network } from './network-layout';

it('never covers a thing or its name, brings linked ones closer, and draws the same picture twice', () => {
  const items = Array.from({ length: 40 }, (_, i) => ({ id: `n${i}`, side: (i % 8) / 8, r: 18, w: 40 + (i % 5) * 12 }));
  const ties = [{ from: 'n0', to: 'n4', strong: true }, { from: 'n4', to: 'absent', strong: true }];
  const net = new Network(items, ties);
  const far = (n: Network, a: string, b: string) => Math.hypot(n.spot(a)!.x - n.spot(b)!.x, n.spot(a)!.y - n.spot(b)!.y);
  for (const a of net.spots) for (const b of net.spots) {
    if (a !== b) expect(Math.abs(a.x - b.x) > a.w + b.w || Math.abs(a.y - b.y) > a.r + b.r + 30, `${a.id} ${b.id}`).toBe(true);
  }
  expect(far(net, 'n0', 'n4')).toBeLessThan(far(new Network(items, []), 'n0', 'n4'));
  expect(new Network(items, ties).spots.map((s) => s.x)).toEqual(net.spots.map((s) => s.x));
});
