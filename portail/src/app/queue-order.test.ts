import { expect, it } from 'vitest';
import type { Render } from '@services/api/types/Render';
import { withRender } from './queue-order';

const r = (id: string, status: Render['status'], created_at: string, priority = 0) => ({ id, status, created_at, priority }) as Render;

it('keeps the order of the program when one render changes', () => {
  const q = { paused: false, max_renders: 1, advised_renders: 1, renders: [r('a', 'running', '1'), r('b', 'queued', '2'), r('c', 'queued', '3', 5), r('d', 'done', '0')] };
  expect(withRender(q, r('a', 'done', '1')).renders.map((x) => x.id)).toEqual(['c', 'b', 'a', 'd']);
  expect(withRender(q, r('e', 'queued', '4')).renders).toHaveLength(5);
});
