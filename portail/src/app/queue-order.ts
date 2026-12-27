import type { QueueState } from '@services/api/types/QueueState';
import type { Render } from '@services/api/types/Render';

const place = { running: 0, queued: 1, done: 2, failed: 2, cancelled: 2 };

/** Same order as the program: running, waiting by priority, then the newest. */
export function withRender(q: QueueState, r: Render): QueueState {
  const renders = [r, ...q.renders.filter((x) => x.id !== r.id)].sort((a, b) => {
    const by = place[a.status] - place[b.status];
    if (by) return by;
    if (a.status === 'queued') return b.priority - a.priority || a.created_at.localeCompare(b.created_at);
    return b.created_at.localeCompare(a.created_at);
  });
  return { ...q, renders };
}
