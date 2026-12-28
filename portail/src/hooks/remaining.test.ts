import { expect, it } from 'vitest';
import { remaining } from './remaining';

it('says how long is left only when it knows', () => {
  const started_at = '2026-12-01T10:00:00Z';
  const at = (sec: number) => new Date(started_at).getTime() + sec * 1000;
  expect(remaining({ status: 'running', progress: 50, started_at }, at(100))).toBe(100);
  expect(remaining({ status: 'running', progress: 3, started_at }, at(100))).toBeUndefined();
  expect(remaining({ status: 'running', progress: 50, started_at }, at(5))).toBeUndefined();
  expect(remaining({ status: 'done', progress: 100, started_at }, at(100))).toBeUndefined();
});
