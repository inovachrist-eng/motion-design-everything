import { describe, expect, it } from 'vitest';
import { compileProject } from '../index.ts';
import { beat, film, textObj, type Json } from './fixtures.ts';

const long = (n: number, schema = 'mde/v9') => {
  const x = film(Array.from({ length: n }, (_, i) => beat(i, [textObj(i)], i ? { camera: { mode: 'track', subject: `t${i}`, framing: 'wide' } } : {}))) as Json;
  x.project.$schema = schema;
  return x as Parameters<typeof compileProject>[0];
};

describe('mde/v9 staging', () => {
  const seq = compileProject(long(16)).ir!.sequences[0]!;
  it('gives each spot one set, and a passage between two neighbours', () => {
    expect(seq.stations.length).toBeGreaterThan(8);
    expect(seq.transitions).toHaveLength(seq.stations.length - 1);
    seq.transitions.forEach((x, i) => {
      expect([x.from, x.to]).toEqual([seq.stations[i]!.originX, seq.stations[i + 1]!.originX]);
      expect(x.end).toBeGreaterThan(x.start);
    });
  });
  it('waits for the first word of an idea before leaving the previous one', () => {
    for (const x of seq.transitions) {
      const first = Math.min(...seq.objects.filter((o) => o.originX === x.to).map((o) => o.life.enter));
      expect(first - x.end).toBeLessThanOrEqual(0);
      const left = seq.objects.filter((o) => o.originX === x.from);
      expect(Math.max(...left.map((o) => o.life.exit))).toBe(x.end);
    }
  });
  it('never relies on one passage only', () => {
    const count = new Map<string, number>();
    seq.transitions.forEach((x, i) => {
      count.set(x.style, (count.get(x.style) ?? 0) + 1);
      if (i > 1) expect(new Set(seq.transitions.slice(i - 2, i + 1).map((y) => y.style)).size).toBeGreaterThan(1);
    });
    expect(count.size).toBeGreaterThanOrEqual(4);
    expect(Math.max(...count.values()) / seq.transitions.length).toBeLessThanOrEqual(0.35);
  });
  it('gives the same film twice', () => {
    expect(compileProject(long(16)).ir).toEqual(compileProject(long(16)).ir);
  });
  it('leaves a v8 film flat, travelling as before', () => {
    const v8 = compileProject(long(16, 'mde/v8')).ir!;
    expect(v8.look).toBe('flat');
    expect(v8.sequences[0]!.stations).toEqual([]);
    expect(v8.sequences[0]!.transitions).toEqual([]);
  });
});
