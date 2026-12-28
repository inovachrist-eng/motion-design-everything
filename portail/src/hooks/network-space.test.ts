import { expect, it } from 'vitest';
import { placeInSpace, project } from './network-space';

const items = Array.from({ length: 40 }, (_, i) => ({ id: `n${i}`, side: (i % 8) / 8, r: 18 }));
const far = (all: ReturnType<typeof placeInSpace>, a: string, b: string) => { const [p, q] = [a, b].map((id) => all.find((s) => s.id === id)!); return Math.hypot(p.x - q.x, p.y - q.y, p.z - q.z); };

it('keeps things apart, brings linked ones closer, and gives the same shape twice', () => {
  const ties = [{ from: 'n0', to: 'n4', strong: true }, { from: 'n4', to: 'absent', strong: true }];
  const all = placeInSpace(items, ties);
  for (const a of all) for (const b of all) if (a !== b) expect(Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z)).toBeGreaterThan(a.r + b.r);
  expect(far(all, 'n0', 'n4')).toBeLessThan(far(placeInSpace(items, []), 'n0', 'n4'));
  expect(placeInSpace(items, ties)).toEqual(all);
});

it('shows what is aimed at in the middle, and the near larger than the far', () => {
  const camera = { yaw: 0.6, pitch: 0.2, far: 900, x: 10, y: 20, z: 30 };
  expect(project({ x: 10, y: 20, z: 30 }, camera, 800, 600)).toMatchObject({ x: 400, y: 300, depth: 900 });
  const flat = { ...camera, yaw: 0, pitch: 0, x: 0, y: 0, z: 0 };
  expect(project({ x: 0, y: 0, z: -200 }, flat, 800, 600).k).toBeGreaterThan(project({ x: 0, y: 0, z: 200 }, flat, 800, 600).k);
  expect(project({ x: 0, y: 0, z: -900 }, flat, 800, 600).k).toBe(0);
});
