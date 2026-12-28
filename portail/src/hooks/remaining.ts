import type { Render } from '@services/api/types/Render';

/** Seconds left, from the pace so far. Silent while it would only be a guess. */
export function remaining(r: Pick<Render, 'progress' | 'started_at' | 'status'>, now = Date.now()): number | undefined {
  if (r.status !== 'running' || !r.started_at || r.progress < 8 || r.progress >= 100) return undefined;
  const spent = (now - new Date(r.started_at).getTime()) / 1000;
  return spent < 20 ? undefined : (spent / r.progress) * (100 - r.progress);
}
